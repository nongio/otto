//! Authoritative host state: sessions, chats and subscriptions.
//!
//! Every mutation happens under one lock, which reduces the action with the
//! same `ahp::reducers` clients use, assigns its `serverSeq`, and queues the
//! resulting messages. Responses to requests are queued under the same lock,
//! so each connection sees snapshots, responses and envelopes in a consistent
//! order.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use ahp::reducers::{
    ReduceOutcome, apply_action_to_chat, apply_action_to_root, apply_action_to_session,
};
use ahp_types::actions::{
    ActionEnvelope, ActionOrigin, ChatDeltaAction, ChatErrorAction, ChatInputAnswerChangedAction,
    ChatInputCompletedAction, ChatInputRequestedAction, ChatPendingMessageRemovedAction,
    ChatPendingMessageSetAction, ChatReasoningAction, ChatResponsePartAction,
    ChatToolCallCompleteAction, ChatToolCallConfirmedAction, ChatToolCallReadyAction,
    ChatToolCallStartAction, ChatTruncatedAction, ChatTurnCancelledAction, ChatTurnCompleteAction,
    ChatTurnStartedAction, ChatTurnsLoadedAction, PartialChatSummary,
    RootActiveSessionsChangedAction, SessionChatAddedAction, SessionChatUpdatedAction,
    SessionCreationFailedAction, SessionDefaultChatChangedAction, SessionInputNeededRemovedAction,
    SessionInputNeededSetAction, SessionIsReadChangedAction, SessionMetaChangedAction,
    SessionReadyAction, SessionTitleChangedAction, StateAction,
};
use ahp_types::commands::{
    CreateSessionParams, DispatchActionParams, DisposeSessionParams, Implementation,
    InitializeParams, InitializeResult, ListSessionsResult, SubscribeParams, SubscribeResult,
    UnsubscribeParams,
};
use ahp_types::common::{JsonObject, StringOrMarkdown};
use ahp_types::errors::ahp_error_codes;
use ahp_types::notifications::{SessionAddedParams, SessionRemovedParams};
use ahp_types::state::{
    AgentInfo, ChatInputAnswer, ChatInputAnswerValue, ChatInputAnswered, ChatInputOption,
    ChatInputQuestion, ChatInputRequest, ChatInputResponseKind, ChatInputSelectedAnswerValue,
    ChatInputSelectedManyAnswerValue, ChatOrigin, ChatState, ChatSummary, ConfirmationOption,
    ConfirmationOptionKind, ErrorInfo, ErrorResponsePart, MarkdownResponsePart, Message,
    MessageAttachment, MessageKind, MessageOrigin, MessageResourceAttachment, PendingMessageKind,
    ReasoningResponsePart, ResourceResponsePart, ResponsePart, RootState, SessionChatInputRequest,
    SessionInputRequest, SessionLifecycle, SessionState, SessionStatus, SessionSummary, Snapshot,
    SnapshotState, ToolCallCancellationReason, ToolCallCompletedState, ToolCallConfirmationReason,
    ToolCallResponsePart, ToolCallResult, ToolCallState, ToolInput, Turn, TurnState,
};
use ahp_types::{PROTOCOL_VERSION, ROOT_RESOURCE_URI};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};

use otto_agents_client::session::SESSION_SCHEME;

use crate::agent::{
    Attachment, Backend, Decision, FoundSession, HistoryPart, HistoryTurn, InputAnswer, McpStdio,
    Mode, Question, QuestionOption, SessionChange, SessionCommand, SessionEvent, SessionSpec,
    TurnOutcome,
};
use crate::dialog::{self, Choice, Prompt, Prompter, Reply};
use crate::elicitation;
use crate::images::SharedImage;
use crate::rpc::{self, RpcError};
use crate::store::{SessionRecord, Store};
use crate::uri;

/// Protocol versions this server implements, most preferred first.
///
/// Only the version of the pinned `ahp-types` crate is listed: the wire types
/// are generated for exactly that version, so offering older ones would
/// promise behaviour this server does not implement.
pub const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &[PROTOCOL_VERSION];

const TITLE_MAX_CHARS: usize = 80;

/// A session's title from a prompt: its first line that says something, cut
/// to [`TITLE_MAX_CHARS`].
fn title_of(prompt: &str) -> String {
    prompt
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
        .chars()
        .take(TITLE_MAX_CHARS)
        .collect()
}

pub type ConnId = u64;

/// A message queued for one connection's writer.
#[derive(Debug)]
pub enum Outgoing {
    Message(Value),
    Close,
}

/// Protocol state for one client connection, owned by its connection task.
pub struct Connection {
    id: ConnId,
    client_id: Option<String>,
    close_requested: bool,
}

impl Connection {
    /// Whether the transport must be closed once queued messages are sent.
    pub fn close_requested(&self) -> bool {
        self.close_requested
    }
}

/// How long a permission question waits on a watching client before it is
/// put to the user in a dialog as well, so a client that shows nothing
/// cannot hold it.
pub const WATCHED_GRACE: Duration = Duration::from_secs(20);

pub struct Host {
    /// Asks the user the questions no client is watching the chat to answer.
    prompter: Arc<dyn Prompter>,
    /// Where sessions are kept between runs, when they are.
    store: Option<Store>,
    /// Held while saving, so two saves never write out of order.
    saving: Mutex<()>,
    state: Mutex<HostState>,
    next_conn: AtomicU64,
}

struct HostState {
    /// The host itself, for the tasks that forward a session's events to it.
    host: Weak<Host>,
    backend: Arc<dyn Backend>,
    /// Sessions changed since they were last saved. `None` when sessions are
    /// not kept.
    unsaved: Option<HashSet<String>>,
    /// `serverSeq` of the last action applied to any channel.
    server_seq: u64,
    root: RootState,
    sessions: BTreeMap<String, Session>,
    chats: HashMap<String, ChatState>,
    /// Chat URI to the URI of the session that owns it.
    chat_sessions: HashMap<String, String>,
    peers: HashMap<ConnId, Peer>,
    /// How long a session's agent may sit with nothing to do before it is
    /// stopped. `None` keeps agents running.
    idle_timeout: Option<Duration>,
    /// How long a watched permission question waits before it is also asked
    /// in a dialog.
    watched_grace: Duration,
    /// Dialogs to take down: questions that were escalated and have since been
    /// settled some other way. Drained once the lock is free, since taking one
    /// down means a call to the renderer.
    withdrawals: Vec<String>,
}

struct Peer {
    outbox: mpsc::UnboundedSender<Outgoing>,
    subscriptions: HashSet<String>,
}

struct Session {
    state: SessionState,
    created_at: String,
    chat: String,
    /// The running agent's commands. `None` until the agent starts, which for
    /// a session restored from the store is when it is next asked something.
    commands: Option<mpsc::UnboundedSender<SessionCommand>>,
    /// The agent's own id for the session, so a new agent process can take
    /// it up again.
    agent_session: Option<String>,
    /// The response part currently receiving streamed chunks.
    open_part: Option<OpenPart>,
    /// Status and title last announced with `root/sessionSummaryChanged`.
    announced: (u32, String),
    /// The agent's permission questions waiting for an answer, by tool call id.
    questions: HashMap<String, Pending>,
    /// The agent's input requests waiting for an answer, by request id.
    inputs: HashMap<String, PendingInput>,
    /// Tool calls that were allowed and have not finished, with the text that
    /// names them.
    tools: HashMap<String, String>,
    /// Counts the session's events and commands, so an idle countdown can
    /// tell whether anything happened while it ran.
    activity: u64,
    /// The agent has a history for the session: it has been given a turn, or
    /// the session has been handed to a terminal, whose agent writes turns
    /// this service never sees. It is what tells the command that resumes a
    /// session from the one that starts it; see [`crate::config::enter_command`].
    written: bool,
    /// The session is handed to its terminal: a turn under way is cancelled
    /// and the agent stopped, so the terminal's agent is the only writer of
    /// the history. Set by `releaseSession`.
    releasing: bool,
    /// Everything this session's prompts attached, handed to each agent
    /// process it starts; see [`crate::attached`]. Kept for as long as this
    /// service runs.
    attached: Vec<Attachment>,
    /// The MCP servers the creating client asked for, given to each agent
    /// process the session starts. Kept for as long as this service runs.
    mcp_servers: Vec<McpStdio>,
    /// What the creating client wants the agent told before its first turn.
    instructions: Option<String>,
    /// The plugin agent the creating client asked the session to run as.
    runs_as: Option<String>,
    /// The files the creating client shows beside the chat.
    subject: Vec<PathBuf>,
    /// What the agent is doing outside the turns started here, as
    /// `SessionStatus` bits the backend reports: shown on top of the chat's.
    outside: u32,
    /// Whether the agent finished since anyone last looked at the session:
    /// the backend says so when the agent finishes, and a client viewing the
    /// session takes it back.
    unread: bool,
    /// Whether the agent's process runs, as the backend last said.
    running: bool,
}

/// The `setMode` request: switch `session`'s agent to the mode `mode_id`, one
/// of those the session's `_meta` lists under `otto.modes.available`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetModeParams {
    session: String,
    mode_id: String,
}

/// A permission question, open in the chat as a tool call waiting for
/// confirmation.
struct Pending {
    turn_id: String,
    reply: oneshot::Sender<Decision>,
    prompt: Prompt,
    /// How the tool call is named in the chat.
    display: String,
    options: Vec<QuestionOption>,
    /// Whether it has also been put to the user in a dialog.
    escalated: bool,
}

/// An agent's question, open in the chat as an input request and mirrored in
/// the session's `inputNeeded`.
struct PendingInput {
    turn_id: String,
    reply: oneshot::Sender<InputAnswer>,
    /// Whether it has also been put to the user in a dialog.
    escalated: bool,
    /// When a client last changed an answer to it. Someone picking options
    /// in Ask is answering, so the grace period before a dialog starts over.
    touched: std::time::Instant,
}

#[derive(Clone, Copy, PartialEq)]
enum PartKind {
    Markdown,
    Reasoning,
}

struct OpenPart {
    kind: PartKind,
    id: String,
}

impl Host {
    pub fn new(backend: Arc<dyn Backend>, prompter: Arc<dyn Prompter>) -> Arc<Self> {
        Self::with_store(backend, prompter, None)
    }

    /// Like [`Host::new`], keeping sessions in `store` between runs. The
    /// sessions stored there are served again from the start, and changes are
    /// written back by [`Host::save`].
    pub fn with_store(
        backend: Arc<dyn Backend>,
        prompter: Arc<dyn Prompter>,
        store: Option<Store>,
    ) -> Arc<Self> {
        let agents = backend.agents();
        let meta = root_meta(backend.as_ref(), &agents);
        let root = RootState {
            agents,
            active_sessions: Some(0),
            terminals: None,
            config: None,
            meta,
        };
        let mut records = store.as_ref().map(Store::load).unwrap_or_default();
        // A backend that keeps its own sessions is the authority on them: a
        // stored session it does not have is not shown, and one it has twice
        // is shown once, the first made. Neither is deleted: the backend may
        // have it again later, as after herdr-core restarts.
        records.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        let mut seen = HashSet::new();
        records.retain(|record| {
            let Some(agent_session) = record.agent_session.as_deref() else {
                return true;
            };
            let Some(has) = backend.exists(&record.session.provider, agent_session) else {
                return true;
            };
            let twin = !seen.insert(agent_session.to_owned());
            if !has || twin {
                tracing::info!(session_uri = %record.resource, twin, "not showing a session the backend does not have, or has twice");
            }
            has && !twin
        });
        let unsaved = store.as_ref().map(|_| HashSet::new());
        let host = Arc::new_cyclic(|host| Self {
            prompter,
            store,
            saving: Mutex::new(()),
            state: Mutex::new(HostState {
                host: host.clone(),
                backend,
                unsaved,
                server_seq: 0,
                root,
                sessions: BTreeMap::new(),
                chats: HashMap::new(),
                chat_sessions: HashMap::new(),
                peers: HashMap::new(),
                idle_timeout: None,
                watched_grace: WATCHED_GRACE,
                withdrawals: Vec::new(),
            }),
            next_conn: AtomicU64::new(1),
        });
        host.lock().restore(records);
        host.watch_sessions();
        host
    }

    /// For a backend that keeps its own sessions: the ones it has that Otto
    /// does not are taken up, and the ones it removes leave Otto too.
    fn watch_sessions(self: &Arc<Self>) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let (changes_tx, mut changes) = mpsc::unbounded_channel::<SessionChange>();
        self.lock().backend.watch_sessions(changes_tx);
        let host = Arc::downgrade(self);
        runtime.spawn(async move {
            while let Some(change) = changes.recv().await {
                let Some(host) = host.upgrade() else {
                    return;
                };
                let mut state = host.lock();
                let agent_session = match change {
                    SessionChange::Found(found) => {
                        host.adopt_session(&mut state, found);
                        continue;
                    }
                    SessionChange::Removed(agent_session) => agent_session,
                    SessionChange::Titled {
                        agent_session,
                        title,
                    } => {
                        state.retitle(&agent_session, &title);
                        continue;
                    }
                };
                let uris: Vec<String> = state
                    .sessions
                    .iter()
                    .filter(|(_, session)| session.agent_session.as_deref() == Some(&agent_session))
                    .map(|(uri, _)| uri.clone())
                    .collect();
                for uri in uris {
                    tracing::info!(session_uri = %uri, "the backend removed the session");
                    host.remove_session(&mut state, uri);
                }
                host.flush_withdrawals(&mut state);
            }
        });
    }

    /// Stops a session's agent once it has had nothing to do for `timeout`;
    /// its next request starts it again. `None`, the default, keeps agents
    /// running until the host stops.
    pub fn set_idle_timeout(&self, timeout: Option<Duration>) {
        let mut state = self.lock();
        state.idle_timeout = timeout;
        let uris: Vec<String> = state.sessions.keys().cloned().collect();
        for uri in uris {
            state.touch(&uri);
        }
    }

    /// Puts a permission question a client is watching to the user in a
    /// dialog once it has waited `grace` unanswered. [`WATCHED_GRACE`] unless
    /// set.
    pub fn set_watched_grace(&self, grace: Duration) {
        self.lock().watched_grace = grace;
    }

    /// Writes the sessions changed since the last save to the store.
    pub fn save(&self) {
        let Some(store) = self.store.as_ref() else {
            return;
        };
        let _saving = self.saving.lock().unwrap_or_else(PoisonError::into_inner);
        let records = self.lock().take_unsaved();
        for record in records {
            if let Err(err) = store.save(&record) {
                tracing::warn!(session = %record.resource, %err, "could not store the session");
            }
        }
    }

    /// Saves every `period` in the background, for as long as the host lives.
    pub fn save_periodically(self: &Arc<Self>, period: Duration) {
        if self.store.is_none() {
            return;
        }
        let host = Arc::downgrade(self);
        tokio::spawn(async move {
            let mut ticks = tokio::time::interval(period);
            loop {
                ticks.tick().await;
                let Some(host) = host.upgrade() else { break };
                // Writing files blocks, so it happens off the runtime's threads.
                if tokio::task::spawn_blocking(move || host.save())
                    .await
                    .is_err()
                {
                    break;
                }
            }
        });
    }

    fn lock(&self) -> MutexGuard<'_, HostState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn connect(&self, outbox: mpsc::UnboundedSender<Outgoing>) -> Connection {
        let id = self.next_conn.fetch_add(1, Ordering::Relaxed);
        let peer = Peer {
            outbox,
            subscriptions: HashSet::new(),
        };
        self.lock().peers.insert(id, peer);
        Connection {
            id,
            client_id: None,
            close_requested: false,
        }
    }

    /// Forgets a connection. Its sessions keep running, and questions it was
    /// the only one watching go to the user in a dialog.
    pub fn disconnect(self: &Arc<Self>, conn: &Connection) {
        let mut state = self.lock();
        state.peers.remove(&conn.id);
        self.escalate_unwatched(&mut state);
    }

    pub fn handle_request(
        self: &Arc<Self>,
        conn: &mut Connection,
        id: Value,
        method: &str,
        params: Value,
    ) {
        let mut state = self.lock();
        let result = match method {
            // The spec requires answering `ping` even before `initialize`.
            "ping" => Ok(Value::Null),
            "initialize" => parse_params(params).and_then(|p| state.initialize(conn, p)),
            _ if conn.client_id.is_none() => Err(RpcError::invalid_request(
                "initialize must be the first request",
            )),
            "subscribe" => parse_params(params).and_then(|p| state.subscribe(conn, p)),
            "listSessions" => to_result(&state.list_sessions()),
            "createSession" => {
                parse_params(params).and_then(|p| self.create_session(&mut state, p))
            }
            "disposeSession" => {
                parse_params(params).and_then(|p| self.dispose_session(&mut state, p))
            }
            "releaseSession" => parse_params(params).and_then(|p| state.release_session(p)),
            "setMode" => parse_params(params).and_then(|p| state.set_mode(p)),
            _ => Err(RpcError::method_not_found(method)),
        };
        let response = match result {
            Ok(result) => rpc::success_response(id, result),
            Err(err) => rpc::error_response(id, &err),
        };
        state.send(conn.id, Outgoing::Message(response));
        // Releasing a session ends its questions, and their dialogs.
        self.flush_withdrawals(&mut state);
    }

    pub fn handle_notification(self: &Arc<Self>, conn: &Connection, method: &str, params: Value) {
        match method {
            "unsubscribe" => match parse_params::<UnsubscribeParams>(params) {
                Ok(params) => {
                    let mut state = self.lock();
                    if let Some(peer) = state.peers.get_mut(&conn.id) {
                        peer.subscriptions.remove(&params.channel);
                    }
                    self.escalate_unwatched(&mut state);
                }
                Err(err) => tracing::debug!("ignoring malformed unsubscribe: {}", err.message),
            },
            "dispatchAction" => match parse_params::<DispatchActionParams>(params) {
                Ok(params) => self.dispatch_client_action(conn, params),
                Err(err) => tracing::debug!("ignoring malformed dispatchAction: {}", err.message),
            },
            _ => tracing::debug!(method, "ignoring unknown notification"),
        }
    }

    fn create_session(
        self: &Arc<Self>,
        state: &mut HostState,
        params: CreateSessionParams,
    ) -> Result<Value, RpcError> {
        let uri = params.channel;
        if uri.len() <= SESSION_SCHEME.len() || !uri.starts_with(SESSION_SCHEME) {
            return Err(RpcError::invalid_params(format!(
                "session URIs look like {SESSION_SCHEME}<id>"
            )));
        }
        if state.sessions.contains_key(&uri) {
            return Err(RpcError::new(
                ahp_error_codes::SESSION_ALREADY_EXISTS,
                format!("session already exists: {uri}"),
            ));
        }
        let provider = match params.provider {
            Some(provider) => provider,
            None => state
                .root
                .agents
                .first()
                .map(|agent| agent.provider.clone())
                .ok_or_else(|| {
                    RpcError::new(
                        ahp_error_codes::PROVIDER_NOT_FOUND,
                        "no agents are configured",
                    )
                })?,
        };
        if !state
            .root
            .agents
            .iter()
            .any(|agent| agent.provider == provider)
        {
            return Err(RpcError::new(
                ahp_error_codes::PROVIDER_NOT_FOUND,
                format!("unknown agent: {provider}"),
            ));
        }
        let cwd = working_directory(params.working_directories)?;
        let mcp_servers = McpStdio::from_meta(params.meta.as_ref());
        let instructions = crate::agent::instructions_from_meta(params.meta.as_ref());
        let runs_as = crate::agent::runs_as_from_meta(params.meta.as_ref());
        let subject = crate::agent::subject_from_meta(params.meta.as_ref());
        // What the agent is given, repeated on the session so a client sees it
        // without having to join the two lists itself. Read-only: these are the
        // desktop's own skills, and this host has no way to write into them.
        let customizations = state
            .root
            .agents
            .iter()
            .find(|agent| agent.provider == provider)
            .and_then(|agent| agent.customizations.clone());

        let now = now();
        let chat_uri = format!("ahp-chat:/{}", uuid::Uuid::new_v4());
        let mut session_state = SessionState {
            customizations,
            ..new_session_state(&provider, &uri::from_path(&cwd))
        };
        // Which app the session belongs to and what it is about, as the
        // creating client said: a session started beside a document in
        // Preview opens there again, from any list that shows it.
        let client_otto = params
            .meta
            .as_ref()
            .and_then(|meta| meta.get("otto"))
            .and_then(Value::as_object);
        for key in ["app", "subject"] {
            if let Some(value) = client_otto.and_then(|otto| otto.get(key)) {
                session_state.meta =
                    with_otto_meta(session_state.meta.take(), key, Some(value.clone()));
            }
        }
        let session = Session {
            state: session_state,
            created_at: now.clone(),
            chat: chat_uri.clone(),
            commands: None,
            agent_session: None,
            open_part: None,
            announced: (SessionStatus::Idle.bits(), String::new()),
            questions: HashMap::new(),
            inputs: HashMap::new(),
            tools: HashMap::new(),
            activity: 0,
            written: false,
            releasing: false,
            attached: Vec::new(),
            mcp_servers,
            instructions,
            runs_as,
            subject,
            outside: 0,
            unread: false,
            running: false,
        };
        self.add_session(state, uri, session, true);
        Ok(Value::Null)
    }

    /// A session the backend has and Otto does not, as one Otto made: it is
    /// listed, and taken up when its agent is running.
    fn adopt_session(self: &Arc<Self>, state: &mut HostState, found: FoundSession) {
        let known = state
            .sessions
            .values()
            .any(|session| session.agent_session.as_deref() == Some(&found.agent_session));
        if known {
            return;
        }
        let provider = match state
            .root
            .agents
            .iter()
            .find(|agent| agent.provider == found.provider)
            .or_else(|| state.root.agents.first())
        {
            Some(agent) => agent.provider.clone(),
            None => return,
        };
        let customizations = state
            .root
            .agents
            .iter()
            .find(|agent| agent.provider == provider)
            .and_then(|agent| agent.customizations.clone());
        let uri = format!("{SESSION_SCHEME}{}", uuid::Uuid::new_v4());
        tracing::info!(session_uri = %uri, agent_session = %found.agent_session, "taking up a session the backend has");
        let mut session_state = SessionState {
            customizations,
            ..new_session_state(&provider, &uri::from_path(&found.cwd))
        };
        if let Some(title) = found.title.as_deref() {
            session_state.title = title_of(title);
        }
        // Already made where the backend keeps it, and openable in its
        // terminal from the start.
        session_state.lifecycle = SessionLifecycle::Ready;
        let terminal = terminal_meta(
            state.backend.as_ref(),
            &session_state,
            Some(&found.agent_session),
            true,
        );
        session_state.meta = with_otto_meta(session_state.meta.take(), "terminal", terminal);
        let session = Session {
            state: session_state,
            created_at: now(),
            chat: format!("ahp-chat:/{}", uuid::Uuid::new_v4()),
            commands: None,
            agent_session: Some(found.agent_session),
            open_part: None,
            announced: (SessionStatus::Idle.bits(), String::new()),
            questions: HashMap::new(),
            inputs: HashMap::new(),
            tools: HashMap::new(),
            activity: 0,
            written: true,
            releasing: false,
            attached: Vec::new(),
            mcp_servers: Vec::new(),
            instructions: None,
            runs_as: None,
            subject: Vec::new(),
            outside: 0,
            unread: false,
            running: false,
        };
        self.add_session(state, uri.clone(), session, found.running);
        state.mark_unsaved(&uri);
        self.flush_withdrawals(state);
    }

    /// Puts a new session in the service and tells every client; `launch`
    /// starts its agent.
    fn add_session(
        self: &Arc<Self>,
        state: &mut HostState,
        uri: String,
        session: Session,
        launch: bool,
    ) {
        let chat_uri = session.chat.clone();
        let now = now();
        let title = session.state.title.clone();
        state.sessions.insert(uri.clone(), session);
        state
            .chats
            .insert(chat_uri.clone(), new_chat_state(&chat_uri, &now));
        state.chat_sessions.insert(chat_uri.clone(), uri.clone());

        let summary = ChatSummary {
            resource: chat_uri.clone(),
            title,
            status: SessionStatus::Idle.bits(),
            activity: None,
            modified_at: now,
            origin: Some(ChatOrigin::User),
            interactivity: None,
            working_directories: None,
        };
        state.apply(
            &uri,
            StateAction::SessionChatAdded(SessionChatAddedAction { summary }),
            None,
        );
        state.apply(
            &uri,
            StateAction::SessionDefaultChatChanged(SessionDefaultChatChangedAction {
                default_chat: Some(chat_uri),
            }),
            None,
        );
        let active_sessions = state.sessions.len() as i64;
        state.apply(
            ROOT_RESOURCE_URI,
            StateAction::RootActiveSessionsChanged(RootActiveSessionsChangedAction {
                active_sessions,
            }),
            None,
        );
        if let Some(session) = state.sessions.get(&uri) {
            let added = SessionAddedParams {
                channel: ROOT_RESOURCE_URI.to_owned(),
                summary: state.summary(&uri, session),
            };
            state.broadcast(ROOT_RESOURCE_URI, "root/sessionAdded", &added);
        }
        if launch {
            state.launch(&uri);
        }
    }

    /// Removes a session for good: its agent stops, its state goes, and so
    /// does its record in the store. The agent keeps its own history, which
    /// nothing here touches.
    fn dispose_session(
        self: &Arc<Self>,
        state: &mut HostState,
        params: DisposeSessionParams,
    ) -> Result<Value, RpcError> {
        let uri = params.channel;
        let Some(session) = state.sessions.get(&uri) else {
            return Err(RpcError::new(
                ahp_error_codes::SESSION_NOT_FOUND,
                format!("no such session: {uri}"),
            ));
        };
        tracing::info!(session_uri = %uri, "disposing of the session");
        if let Some(agent_session) = session.agent_session.as_deref() {
            state.backend.forget(&session.state.provider, agent_session);
        }
        self.remove_session(state, uri);
        Ok(Value::Null)
    }

    /// Takes `uri` out of the service: its agent, chat, subscriptions and
    /// stored record, telling every client.
    fn remove_session(&self, state: &mut HostState, uri: String) {
        let Some(session) = state.sessions.remove(&uri) else {
            return;
        };
        // Dropping the commands ends the agent's session and its process.
        drop(session.commands);
        state.chats.remove(&session.chat);
        state.chat_sessions.remove(&session.chat);
        if let Some(unsaved) = state.unsaved.as_mut() {
            unsaved.remove(&uri);
        }
        for peer in state.peers.values_mut() {
            peer.subscriptions.remove(&uri);
            peer.subscriptions.remove(&session.chat);
        }
        if let Some(store) = self.store.as_ref() {
            if let Err(err) = store.delete(&uri) {
                tracing::warn!(session_uri = %uri, %err, "could not remove the stored session");
            }
        }
        let active_sessions = state.sessions.len() as i64;
        state.apply(
            ROOT_RESOURCE_URI,
            StateAction::RootActiveSessionsChanged(RootActiveSessionsChangedAction {
                active_sessions,
            }),
            None,
        );
        let removed = SessionRemovedParams {
            channel: ROOT_RESOURCE_URI.to_owned(),
            session: uri,
        };
        state.broadcast(ROOT_RESOURCE_URI, "root/sessionRemoved", &removed);
    }

    fn dispatch_client_action(&self, conn: &Connection, params: DispatchActionParams) {
        let Some(client_id) = conn.client_id.clone() else {
            return;
        };
        let origin = ActionOrigin {
            client_id,
            client_seq: params.client_seq,
        };
        let channel = params.channel;
        let mut state = self.lock();

        // A client viewing the session has read what the agent finished.
        if let StateAction::SessionIsReadChanged(changed) = &params.action {
            if state.sessions.contains_key(&channel) {
                state.set_read(&channel, changed.is_read, Some(origin));
                state.sync_summaries(&channel);
                self.flush_withdrawals(&mut state);
                return;
            }
        }
        // What a client keeps with a session, in its `_meta`: Preview's marks.
        if let StateAction::SessionMetaChanged(changed) = &params.action {
            if state.sessions.contains_key(&channel) {
                let meta = changed.meta.clone();
                state.set_client_meta(&channel, meta.as_ref(), origin);
                self.flush_withdrawals(&mut state);
                return;
            }
        }
        let Some(session_uri) = state.chat_sessions.get(&channel).cloned() else {
            if channel == ROOT_RESOURCE_URI || state.sessions.contains_key(&channel) {
                let reason = "this host does not accept client actions on this channel yet";
                state.reject(conn.id, channel, params.action, origin, reason);
            }
            // Actions on unknown channels are ignored silently, as the spec requires.
            return;
        };

        let accepted = match &params.action {
            StateAction::ChatTurnStarted(_) => state.check_turn_start(&session_uri, &channel),
            StateAction::ChatTurnCancelled(action) => {
                state.check_turn_cancel(&channel, &action.turn_id)
            }
            StateAction::ChatPendingMessageSet(action) => HostState::check_queued(action),
            StateAction::ChatToolCallConfirmed(action) => {
                state.check_confirmation(&session_uri, action)
            }
            StateAction::ChatInputAnswerChanged(action) => {
                state.check_answer(&session_uri, &channel, action)
            }
            StateAction::ChatInputCompleted(action) => {
                state.check_completion(&session_uri, &channel, action)
            }
            _ => Err("this host does not support this action yet"),
        };
        if let Err(reason) = accepted {
            state.reject(conn.id, channel, params.action, origin, reason);
            return;
        }

        match params.action {
            StateAction::ChatTurnStarted(action) => {
                state.start_turn(&session_uri, action, Some(origin))
            }
            StateAction::ChatTurnCancelled(action) => {
                let turn_id = action.turn_id.clone();
                let cancelled = StateAction::ChatTurnCancelled(action);
                state.apply(&channel, cancelled, Some(origin));
                state.drop_turn_requests(&session_uri, &turn_id);
                state.send_command(&session_uri, SessionCommand::Cancel { turn_id });
            }
            StateAction::ChatToolCallConfirmed(action) => {
                state.confirm(&session_uri, &channel, action, Some(origin))
            }
            StateAction::ChatInputAnswerChanged(action) => {
                let request_id = action.request_id.clone();
                let changed = StateAction::ChatInputAnswerChanged(action);
                state.apply(&channel, changed, Some(origin));
                if let Some(pending) = state
                    .sessions
                    .get_mut(&session_uri)
                    .and_then(|session| session.inputs.get_mut(&request_id))
                {
                    pending.touched = std::time::Instant::now();
                }
                state.mirror_input(&session_uri, &channel, &request_id);
            }
            StateAction::ChatInputCompleted(action) => {
                state.complete_input(&session_uri, &channel, action, Some(origin))
            }
            queued => {
                state.apply(&channel, queued, Some(origin));
                state.start_next_queued(&session_uri);
            }
        }
        state.sync_summaries(&session_uri);
        state.touch(&session_uri);
        self.flush_withdrawals(&mut state);
    }

    fn on_session_event(self: &Arc<Self>, session_uri: &str, event: SessionEvent) {
        let mut state = self.lock();
        let Some(chat_uri) = state.sessions.get(session_uri).map(|s| s.chat.clone()) else {
            return;
        };
        match event {
            SessionEvent::Ready { agent_session } => {
                state.agent_ready(session_uri, agent_session);
                // The history, when the agent had one, came before this.
                state.set_loading(session_uri, false);
                state.start_next_queued(session_uri);
            }
            SessionEvent::CreationFailed(message) => {
                state.set_loading(session_uri, false);
                state.agent_failed(session_uri, &chat_uri, message)
            }
            SessionEvent::HistoryLoaded { turns } => {
                state.rebuild_chat(&chat_uri, turns);
                state.set_loading(session_uri, false);
            }
            SessionEvent::Outside(bits) => {
                let read = SessionStatus::from_bits(bits).contains(SessionStatus::IsRead);
                if let Some(session) = state.sessions.get_mut(session_uri) {
                    session.outside = bits & !SessionStatus::IsRead.bits();
                }
                state.set_read(session_uri, read, None);
            }
            SessionEvent::RequestWithdrawn(id) => {
                state.withdraw_request(session_uri, &chat_uri, &id);
            }
            SessionEvent::TurnStarted { turn_id, prompt } => {
                state.start_outside_turn(session_uri, &chat_uri, turn_id, prompt);
            }
            SessionEvent::Running(running) => {
                let changed = state.sessions.get_mut(session_uri).is_some_and(|session| {
                    std::mem::replace(&mut session.running, running) != running
                });
                if changed {
                    let changed = json!({
                        "channel": ROOT_RESOURCE_URI,
                        "session": session_uri,
                        "changes": {},
                    });
                    state.broadcast(ROOT_RESOURCE_URI, "root/sessionSummaryChanged", &changed);
                }
            }
            SessionEvent::Active => {
                if let Some(chat) = state.chats.get_mut(&chat_uri) {
                    chat.modified_at = now();
                }
            }
            SessionEvent::ModesChanged { current, available } => {
                state.set_modes(session_uri, &current, &available)
            }
            SessionEvent::MessageChunk { turn_id, text } => {
                state.stream(session_uri, &chat_uri, turn_id, PartKind::Markdown, text)
            }
            SessionEvent::ThoughtChunk { turn_id, text } => {
                state.stream(session_uri, &chat_uri, turn_id, PartKind::Reasoning, text)
            }
            SessionEvent::MessageImage { turn_id, image } => {
                state.share_image(session_uri, &chat_uri, turn_id, &image)
            }
            SessionEvent::TurnEnded { turn_id, outcome } => {
                state.end_turn(session_uri, &chat_uri, turn_id, outcome);
                // The agent is free again, so the next queued message can run.
                state.start_next_queued(session_uri);
                state.release_if_idle(session_uri);
            }
            SessionEvent::PermissionRequested {
                turn_id,
                question,
                reply,
            } => {
                let tool_call_id = question.tool_call_id.clone();
                let opened = state.open_question(session_uri, &chat_uri, turn_id, *question, reply);
                // A client watching the chat can answer it there, for a
                // while; otherwise the user is asked in a dialog.
                if opened && !state.watched(&chat_uri) {
                    self.escalate(
                        &mut state,
                        session_uri,
                        &tool_call_id,
                        "no client is watching",
                        false,
                    );
                } else if opened {
                    self.escalate_after(state.watched_grace, session_uri, &tool_call_id);
                }
            }
            SessionEvent::InputRequested {
                turn_id,
                request,
                reply,
            } => {
                let request_id = request.id.clone();
                let opened = state.open_input(session_uri, &chat_uri, turn_id, request, reply);
                // As for a permission request: a client watching the chat can
                // answer it there, for a while; otherwise the user is asked in
                // a dialog. A client that subscribes and shows nothing would
                // else hold the agent's question open for good.
                if opened && !state.watched(&chat_uri) {
                    self.escalate_input(&mut state, session_uri, &request_id, false);
                } else if opened {
                    self.escalate_input_after(state.watched_grace, session_uri, &request_id);
                }
            }
            SessionEvent::ToolCallStarted {
                turn_id,
                tool_call_id,
                tool_name,
                title,
                input,
            } => state.start_tool(
                session_uri,
                &chat_uri,
                turn_id,
                tool_call_id,
                tool_name,
                title,
                input,
            ),
            SessionEvent::ToolCallFinished {
                turn_id,
                tool_call_id,
                success,
            } => state.finish_tool(session_uri, &chat_uri, turn_id, &tool_call_id, success),
        }
        state.sync_summaries(session_uri);
        state.touch(session_uri);
        self.flush_withdrawals(&mut state);
    }

    /// Takes down every dialog whose question has since been settled another
    /// way. Called with the lock held and released before the calls go out.
    fn flush_withdrawals(&self, state: &mut HostState) {
        if state.withdrawals.is_empty() {
            return;
        }
        let cookies = std::mem::take(&mut state.withdrawals);
        let prompter = Arc::clone(&self.prompter);
        tokio::spawn(async move {
            for cookie in cookies {
                prompter.withdraw(&cookie).await;
            }
        });
    }

    /// Escalates the question at `tool_call_id` once `grace` has passed, if
    /// it is still waiting by then.
    fn escalate_after(self: &Arc<Self>, grace: Duration, session_uri: &str, tool_call_id: &str) {
        let host = Arc::downgrade(self);
        let (session_uri, tool_call_id) = (session_uri.to_owned(), tool_call_id.to_owned());
        tokio::spawn(async move {
            tokio::time::sleep(grace).await;
            let Some(host) = host.upgrade() else {
                return;
            };
            let mut state = host.lock();
            // A client still watching may be answering it right now: the
            // dialog then waits beside it rather than taking the keyboard.
            let quiet = state.session_watched(&session_uri);
            host.escalate(
                &mut state,
                &session_uri,
                &tool_call_id,
                "unanswered past the grace period",
                quiet,
            );
        });
    }

    /// Escalates the input request at `request_id` once `grace` has passed,
    /// if it is still waiting by then.
    fn escalate_input_after(
        self: &Arc<Self>,
        grace: Duration,
        session_uri: &str,
        request_id: &str,
    ) {
        let host = Arc::downgrade(self);
        let (session_uri, request_id) = (session_uri.to_owned(), request_id.to_owned());
        tokio::spawn(async move {
            let mut wait = grace;
            loop {
                tokio::time::sleep(wait).await;
                let Some(host) = host.upgrade() else {
                    return;
                };
                let mut state = host.lock();
                let Some(idle) = state
                    .sessions
                    .get(&session_uri)
                    .and_then(|session| session.inputs.get(&request_id))
                    .map(|pending| pending.touched.elapsed())
                else {
                    return;
                };
                if idle < grace {
                    wait = grace - idle;
                    continue;
                }
                let quiet = state.session_watched(&session_uri);
                host.escalate_input(&mut state, &session_uri, &request_id, quiet);
                return;
            }
        });
    }

    /// Puts a pending question to the user through the prompter, and answers
    /// it with what they say there, unless a client answers it first. `why`
    /// names the reason in the log.
    fn escalate(
        self: &Arc<Self>,
        state: &mut HostState,
        session_uri: &str,
        tool_call_id: &str,
        why: &str,
        quiet: bool,
    ) {
        let Some(pending) = state
            .sessions
            .get_mut(session_uri)
            .and_then(|session| session.questions.get_mut(tool_call_id))
        else {
            return;
        };
        if pending.escalated {
            return;
        }
        pending.escalated = true;
        tracing::info!(session_uri, tool_call_id, "{why}; asking in a dialog");
        let opens = state
            .sessions
            .get(session_uri)
            .map_or(dialog::Opens::Ask, |session| {
                dialog::Opens::of(session.state.meta.as_ref())
            });
        let pending = state
            .sessions
            .get(session_uri)
            .and_then(|session| session.questions.get(tool_call_id))
            .expect("checked above");
        let prompt = Prompt {
            open: opens.label(),
            cookie: dialog_cookie(session_uri, tool_call_id),
            quiet,
            ..pending.prompt.clone()
        };
        let prompter = Arc::clone(&self.prompter);
        let host = Arc::downgrade(self);
        let (session_uri, tool_call_id) = (session_uri.to_owned(), tool_call_id.to_owned());
        tokio::spawn(async move {
            let reply = prompter.ask(prompt).await;
            let Some(host) = host.upgrade() else {
                return;
            };
            match reply {
                Reply::Open => {
                    let grace = {
                        let mut state = host.lock();
                        state.unescalate(&session_uri, &tool_call_id);
                        state.watched_grace
                    };
                    opens.open(prompter.as_ref(), &session_uri);
                    // Should Ask not come up, or not be answered in, the
                    // question comes back rather than waiting on nobody.
                    host.escalate_after(grace, &session_uri, &tool_call_id);
                }
                Reply::Granted(picks) => {
                    let picked = picks
                        .into_iter()
                        .find(|(group, _)| group == dialog::CHOICE_GROUP)
                        .map(|(_, option)| option);
                    host.lock()
                        .answer_from_dialog(&session_uri, &tool_call_id, true, picked)
                }
                Reply::Denied => {
                    host.lock()
                        .answer_from_dialog(&session_uri, &tool_call_id, false, None)
                }
                // Taken down, or never shown: not an answer. A client watching
                // the chat can still give one; with nobody watching, the
                // request is denied rather than left waiting on nobody.
                Reply::Ended | Reply::Unavailable => {
                    let mut state = host.lock();
                    state.unescalate(&session_uri, &tool_call_id);
                    if !state.session_watched(&session_uri) {
                        state.answer_from_dialog(&session_uri, &tool_call_id, false, None);
                    }
                }
            }
        });
    }

    /// Puts a pending input request to the user through the prompter, and
    /// answers it with what they say there, unless a client answers it first.
    /// Select questions are asked in the dialog itself; anything else can only
    /// be answered in Ask, which the dialog offers to open.
    fn escalate_input(
        self: &Arc<Self>,
        state: &mut HostState,
        session_uri: &str,
        request_id: &str,
        quiet: bool,
    ) {
        let Some(session) = state.sessions.get(session_uri) else {
            return;
        };
        let Some(request) = state.input_request(&session.chat, request_id).cloned() else {
            return;
        };
        let agent = state
            .root
            .agents
            .iter()
            .find(|agent| agent.provider == session.state.provider)
            .map_or_else(
                || "The agent".to_owned(),
                |agent| agent.display_name.clone(),
            );
        let provider = session.state.provider.clone();
        let session_meta = session.state.meta.clone();
        let icon = state.backend.icon(&provider);
        let Some(pending) = state
            .sessions
            .get_mut(session_uri)
            .and_then(|session| session.inputs.get_mut(request_id))
        else {
            return;
        };
        if pending.escalated {
            return;
        }
        pending.escalated = true;
        tracing::info!(
            session_uri,
            request_id,
            "no client is watching; asking in a dialog"
        );
        let opens = dialog::Opens::of(session_meta.as_ref());
        let prompt = Prompt {
            cookie: dialog_cookie(session_uri, request_id),
            quiet,
            open: opens.label(),
            ..question_prompt(&agent, &provider, icon, &request)
        };
        let prompter = Arc::clone(&self.prompter);
        let host = Arc::downgrade(self);
        let (session_uri, request_id) = (session_uri.to_owned(), request_id.to_owned());
        tokio::spawn(async move {
            let reply = prompter.ask(prompt).await;
            let Some(host) = host.upgrade() else {
                return;
            };
            let (response, answers) = match reply {
                Reply::Granted(selections) => (
                    ChatInputResponseKind::Accept,
                    selected(&request, selections),
                ),
                // Skipped, or dismissed: the agent carries on without an
                // answer, as it does when a permission dialog goes away.
                Reply::Denied | Reply::Ended => (ChatInputResponseKind::Decline, HashMap::new()),
                Reply::Open => {
                    let grace = {
                        let mut state = host.lock();
                        state.unescalate_input(&session_uri, &request_id);
                        state.watched_grace
                    };
                    opens.open(prompter.as_ref(), &session_uri);
                    // As for a permission question.
                    host.escalate_input_after(grace, &session_uri, &request_id);
                    return;
                }
                // The question stays in the chat, for a client to answer.
                Reply::Unavailable => return,
            };
            let mut state = host.lock();
            let Some(chat_uri) = state.sessions.get(&session_uri).map(|s| s.chat.clone()) else {
                return;
            };
            // The dialog answered, so it has closed itself: nothing to take
            // down.
            if let Some(pending) = state
                .sessions
                .get_mut(&session_uri)
                .and_then(|session| session.inputs.get_mut(&request_id))
            {
                pending.escalated = false;
            }
            let action = ChatInputCompletedAction {
                request_id,
                response,
                answers: (!answers.is_empty()).then_some(answers),
            };
            state.complete_input(&session_uri, &chat_uri, action, None);
            state.sync_summaries(&session_uri);
            state.touch(&session_uri);
        });
    }

    /// Escalates every pending question that no client is watching any more.
    fn escalate_unwatched(self: &Arc<Self>, state: &mut HostState) {
        let mut questions = Vec::new();
        let mut inputs = Vec::new();
        for (uri, session) in &state.sessions {
            if state.watched(&session.chat) {
                continue;
            }
            questions.extend(
                session
                    .questions
                    .iter()
                    .filter(|(_, pending)| !pending.escalated)
                    .map(|(id, _)| (uri.clone(), id.clone())),
            );
            inputs.extend(
                session
                    .inputs
                    .iter()
                    .filter(|(_, pending)| !pending.escalated)
                    .map(|(id, _)| (uri.clone(), id.clone())),
            );
        }
        for (session_uri, tool_call_id) in questions {
            self.escalate(
                state,
                &session_uri,
                &tool_call_id,
                "no client is watching",
                false,
            );
        }
        for (session_uri, request_id) in inputs {
            self.escalate_input(state, &session_uri, &request_id, false);
        }
    }
}

impl HostState {
    /// Serves the sessions an earlier run stored. Their agents start when they
    /// are next asked something. A turn that was running when that run ended
    /// never finished, so it ends in an error; requests queued behind it start.
    fn restore(&mut self, records: Vec<SessionRecord>) {
        let mut restored = Vec::new();
        for record in records {
            let SessionRecord {
                resource,
                created_at,
                agent_session,
                session: mut state,
                chat,
                written: record_written,
                client,
                ..
            } = record;
            let client = client.as_ref();
            if self.sessions.contains_key(&resource) || self.chats.contains_key(&chat.resource) {
                continue;
            }
            // A session whose agent never started gets another go with its
            // next request.
            if !matches!(state.lifecycle, SessionLifecycle::Ready) {
                state.lifecycle = SessionLifecycle::Ready;
                state.creation_error = None;
            }
            // The questions an earlier run was waiting on went with its agent.
            for request in state.input_needed.clone().into_iter().flatten() {
                if let SessionInputRequest::ChatInput(request) = request {
                    let removed =
                        StateAction::SessionInputNeededRemoved(SessionInputNeededRemovedAction {
                            id: request.id,
                        });
                    apply_action_to_session(&mut state, &removed);
                }
            }
            // From today's configuration, which may name another terminal
            // than the one the session was saved with. The modes the agent
            // last advertised stay, so a client can show them before the
            // agent is started again; a load still on the way went with the
            // earlier run.
            // The stored turns are dropped, so the record's own flag is what
            // says whether the agent has a history for the session.
            let written = record_written || !chat.turns.is_empty();
            let terminal = terminal_meta(
                self.backend.as_ref(),
                &state,
                agent_session.as_deref(),
                written,
            );
            state.meta = with_otto_meta(state.meta.take(), "loading", None);
            state.meta = with_otto_meta(state.meta.take(), "terminal", terminal);
            let chat_uri = chat.resource.clone();
            let session = Session {
                written,
                announced: (chat.status, state.title.clone()),
                state,
                created_at,
                chat: chat_uri.clone(),
                commands: None,
                agent_session,
                open_part: None,
                questions: HashMap::new(),
                inputs: HashMap::new(),
                tools: HashMap::new(),
                activity: 0,
                releasing: false,
                attached: Vec::new(),
                mcp_servers: McpStdio::from_meta(client),
                instructions: crate::agent::instructions_from_meta(client),
                runs_as: crate::agent::runs_as_from_meta(client),
                subject: crate::agent::subject_from_meta(client),
                outside: 0,
                unread: false,
                running: false,
            };
            self.sessions.insert(resource.clone(), session);
            self.chats.insert(chat_uri.clone(), chat);
            self.chat_sessions
                .insert(chat_uri.clone(), resource.clone());
            restored.push((resource, chat_uri));
        }
        if restored.is_empty() {
            return;
        }
        tracing::info!(count = restored.len(), "sessions restored");
        self.root.active_sessions = Some(self.sessions.len() as i64);
        for (session_uri, chat_uri) in restored {
            let interrupted = self
                .chats
                .get(&chat_uri)
                .and_then(|chat| chat.active_turn.as_ref())
                .map(|turn| turn.id.clone());
            if let Some(turn_id) = interrupted {
                let outcome =
                    TurnOutcome::Failed("otto-agents stopped before the turn finished".into());
                self.end_turn(&session_uri, &chat_uri, turn_id, outcome);
            }
            self.start_next_queued(&session_uri);
            self.sync_summaries(&session_uri);
        }
        // Agents still running without the service, in terminals that
        // outlived it, are taken up again now rather than when first opened.
        let live: Vec<String> = self
            .sessions
            .iter()
            .filter(|(_, session)| !agent_running(session))
            .filter(|(_, session)| {
                session
                    .agent_session
                    .as_deref()
                    .is_some_and(|agent_session| {
                        self.backend.live(&session.state.provider, agent_session)
                    })
            })
            .map(|(uri, _)| uri.clone())
            .collect();
        for session_uri in live {
            tracing::info!(session_uri, "taking up a session still running outside");
            self.launch(&session_uri);
        }
    }

    /// The sessions changed since the last save, as records to store.
    fn take_unsaved(&mut self) -> Vec<SessionRecord> {
        let Some(unsaved) = self.unsaved.as_mut() else {
            return Vec::new();
        };
        let uris: Vec<String> = unsaved.drain().collect();
        uris.into_iter()
            .filter_map(|uri| {
                let session = self.sessions.get(&uri)?;
                let mut chat = self.chats.get(&session.chat)?.clone();
                // The turns are the agent's, replayed by `session/load` when
                // the session is opened. The record keeps only what the
                // session list needs to draw a row.
                chat.turns = Vec::new();
                chat.turns_next_cursor = None;
                let written = session.written;
                let mut record = SessionRecord::new(
                    uri,
                    session.created_at.clone(),
                    session.agent_session.clone(),
                    session.state.clone(),
                    chat,
                    written,
                );
                record.client = crate::agent::client_meta(
                    &session.mcp_servers,
                    session.instructions.as_deref(),
                    session.runs_as.as_deref(),
                    &session.subject,
                );
                Some(record)
            })
            .collect()
    }

    /// Notes that the dialog raised for `id` should come down: its question
    /// has just been settled another way, and a panel left up would be asking
    /// about something already decided.
    fn withdraw_dialog(&mut self, session_uri: &str, id: &str, escalated: bool) {
        if escalated {
            self.withdrawals.push(dialog_cookie(session_uri, id));
        }
    }

    fn mark_unsaved(&mut self, session_uri: &str) {
        if let Some(unsaved) = self.unsaved.as_mut() {
            unsaved.insert(session_uri.to_owned());
        }
    }

    /// Starts the session's agent, taking up the agent's own session again
    /// when there is one, and forwards what the agent reports to the host.
    fn launch(&mut self, session_uri: &str) {
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        let cwd = session_cwd(&session.state);
        let (commands, command_rx) = mpsc::unbounded_channel();
        let (events, mut event_rx) = mpsc::unbounded_channel();
        session.commands = Some(commands);
        session.releasing = false;
        let spec = SessionSpec {
            provider: session.state.provider.clone(),
            cwd,
            resume: session.agent_session.clone(),
            attached: session.attached.clone(),
            mcp_servers: session.mcp_servers.clone(),
            instructions: session.instructions.clone(),
            runs_as: session.runs_as.clone(),
            subject: session.subject.clone(),
        };
        self.backend.start(spec, command_rx, events);
        let host = self.host.clone();
        let session_uri = session_uri.to_owned();
        tokio::spawn(async move {
            while let Some(event) = event_rx.recv().await {
                let Some(host) = host.upgrade() else { break };
                host.on_session_event(&session_uri, event);
            }
        });
    }

    /// The agent is up. A new session becomes ready; one carried on after a
    /// restart already is, and only learns the agent's id.
    fn agent_ready(&mut self, session_uri: &str, agent_session: Option<String>) {
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        let ready = matches!(session.state.lifecycle, SessionLifecycle::Ready);
        if agent_session.is_some() && session.agent_session != agent_session {
            session.agent_session = agent_session;
            // Knowing the agent's id is what makes the session openable in a
            // terminal; clients read the command from the session's `_meta`.
            let terminal = terminal_meta(
                self.backend.as_ref(),
                &session.state,
                session.agent_session.as_deref(),
                session.written,
            );
            let meta = with_otto_meta(session.state.meta.clone(), "terminal", terminal);
            if meta != session.state.meta {
                let changed = StateAction::SessionMetaChanged(SessionMetaChangedAction { meta });
                self.apply(session_uri, changed, None);
            }
            self.mark_unsaved(session_uri);
        }
        if !ready {
            let ready = StateAction::SessionReady(SessionReadyAction {});
            self.apply(session_uri, ready, None);
        }
    }

    /// The agent now has a history for the session, so it is entered the way
    /// a written session is; see [`crate::config::enter_command`].
    fn mark_written(&mut self, session_uri: &str) {
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        if std::mem::replace(&mut session.written, true) {
            return;
        }
        self.refresh_terminal_meta(session_uri);
        self.mark_unsaved(session_uri);
    }

    /// Rewrites the session's `otto.terminal` from what it knows now: the
    /// command that enters an unwritten session differs from the one that
    /// resumes a written one.
    fn refresh_terminal_meta(&mut self, session_uri: &str) {
        let Some(session) = self.sessions.get(session_uri) else {
            return;
        };
        let terminal = terminal_meta(
            self.backend.as_ref(),
            &session.state,
            session.agent_session.as_deref(),
            session.written,
        );
        let meta = with_otto_meta(session.state.meta.clone(), "terminal", terminal);
        if meta != session.state.meta {
            let changed = StateAction::SessionMetaChanged(SessionMetaChangedAction { meta });
            self.apply(session_uri, changed, None);
            self.mark_unsaved(session_uri);
        }
    }

    /// The agent did not start. A new session fails to be created. A session
    /// already under way fails the turn the agent was started for, and tries
    /// the agent again with its next request.
    fn agent_failed(&mut self, session_uri: &str, chat_uri: &str, message: String) {
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        session.commands = None;
        if matches!(session.state.lifecycle, SessionLifecycle::Creating) {
            // The message reaches the client that asked, but an agent that
            // will not start is the first thing anyone looks in the journal
            // for — and "command not found" lives here.
            tracing::warn!(session_uri, %message, "the agent could not be started");
            let failed = StateAction::SessionCreationFailed(SessionCreationFailedAction {
                error: error_info("agentStartFailed", message),
            });
            self.apply(session_uri, failed, None);
            return;
        }
        let turn_id = self
            .chats
            .get(chat_uri)
            .and_then(|chat| chat.active_turn.as_ref())
            .map(|turn| turn.id.clone());
        match turn_id {
            Some(turn_id) => {
                self.end_turn(session_uri, chat_uri, turn_id, TurnOutcome::Failed(message))
            }
            None => tracing::warn!(session_uri, %message, "the agent could not be started"),
        }
    }

    /// Whether the session's agent has nothing to do: no turn running, nothing
    /// queued, no question waiting and no allowed tool call still running.
    fn idle(&self, session_uri: &str) -> bool {
        let Some(session) = self.sessions.get(session_uri) else {
            return false;
        };
        let chat_busy = self.chats.get(&session.chat).is_some_and(|chat| {
            chat.active_turn.is_some()
                || chat
                    .queued_messages
                    .as_ref()
                    .is_some_and(|queue| !queue.is_empty())
        });
        !chat_busy
            && session.questions.is_empty()
            && session.inputs.is_empty()
            && session.tools.is_empty()
    }

    /// Records activity on the session, which restarts its idle countdown,
    /// and starts a new countdown when its running agent has nothing to do.
    fn touch(&mut self, session_uri: &str) {
        let Some(timeout) = self.idle_timeout else {
            return;
        };
        let idle = self.idle(session_uri);
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        session.activity += 1;
        if !idle || session.commands.is_none() {
            return;
        }
        let activity = session.activity;
        let host = self.host.clone();
        let session_uri = session_uri.to_owned();
        tokio::spawn(async move {
            tokio::time::sleep(timeout).await;
            if let Some(host) = host.upgrade() {
                host.lock().stop_idle(&session_uri, activity);
            }
        });
    }

    /// Stops the session's agent when nothing happened since the countdown
    /// that ends here began. Closing its commands ends the agent's session,
    /// and the process with it; that exit is expected, and reports nothing.
    /// The session's state stays, and its next request starts the agent again.
    fn stop_idle(&mut self, session_uri: &str, activity: u64) {
        let idle = self.idle(session_uri);
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        if session.activity != activity || !idle || session.commands.is_none() {
            return;
        }
        tracing::info!(session_uri, "stopping the idle agent");
        session.commands = None;
    }

    /// Hands the session to its terminal. The terminal's agent starts on the
    /// same history at once, so a turn under way here is cancelled and this
    /// host's agent stops: left running, it would keep writing beside the
    /// terminal and fork the history. Anything queued stays queued. The next
    /// time the session is opened here its history is loaded afresh, with
    /// whatever the terminal added.
    fn release_session(&mut self, params: DisposeSessionParams) -> Result<Value, RpcError> {
        let uri = params.channel;
        let Some(session) = self.sessions.get_mut(&uri) else {
            return Err(RpcError::new(
                ahp_error_codes::SESSION_NOT_FOUND,
                format!("no such session: {uri}"),
            ));
        };
        session.releasing = true;
        let chat_uri = session.chat.clone();
        // From here the terminal's agent writes the history, and this service
        // never sees those turns: the session is entered as a written one
        // whatever it looked like when it was handed over.
        self.mark_written(&uri);
        let active = self
            .chats
            .get(&chat_uri)
            .and_then(|chat| chat.active_turn.as_ref())
            .map(|turn| turn.id.clone());
        if let Some(turn_id) = active {
            tracing::info!(session_uri = %uri, "cancelling the turn under way for the terminal");
            self.send_command(
                &uri,
                SessionCommand::Cancel {
                    turn_id: turn_id.clone(),
                },
            );
            // Ends its questions and dialogs with it.
            self.end_turn(&uri, &chat_uri, turn_id, TurnOutcome::Cancelled);
        }
        self.release_if_idle(&uri);
        Ok(Value::Null)
    }

    /// Switches the session's agent to one of the modes it advertised, as
    /// the session's `_meta` lists them under `otto.modes`. The agent's own
    /// answer is what moves the current mode; a refusal leaves it be.
    fn set_mode(&mut self, params: SetModeParams) -> Result<Value, RpcError> {
        let uri = params.session;
        let Some(session) = self.sessions.get(&uri) else {
            return Err(RpcError::new(
                ahp_error_codes::SESSION_NOT_FOUND,
                format!("no such session: {uri}"),
            ));
        };
        let known = modes_meta(session.state.meta.as_ref())
            .and_then(|modes| modes.get("available")?.as_array())
            .is_some_and(|available| {
                available
                    .iter()
                    .any(|mode| mode.get("id").and_then(Value::as_str) == Some(&params.mode_id))
            });
        if !known {
            return Err(RpcError::invalid_params(format!(
                "the agent offers no mode {:?}",
                params.mode_id
            )));
        }
        tracing::info!(session_uri = %uri, mode = %params.mode_id, "switching the agent's mode");
        self.send_command(
            &uri,
            SessionCommand::SetMode {
                mode_id: params.mode_id,
            },
        );
        self.touch(&uri);
        Ok(Value::Null)
    }

    /// Stops the agent of a session that is being handed over, once it is
    /// idle. Called wherever a session may have just become idle.
    fn release_if_idle(&mut self, session_uri: &str) {
        let releasing = self
            .sessions
            .get(session_uri)
            .is_some_and(|session| session.releasing && session.commands.is_some());
        // What is queued waits for the session to be opened here again.
        let busy = self.sessions.get(session_uri).is_some_and(|session| {
            self.chats
                .get(&session.chat)
                .is_some_and(|chat| chat.active_turn.is_some())
                || !session.questions.is_empty()
                || !session.inputs.is_empty()
                || !session.tools.is_empty()
        });
        if !releasing || busy {
            return;
        }
        if let Some(session) = self.sessions.get_mut(session_uri) {
            tracing::info!(session_uri, "handing the session to its terminal");
            session.commands = None;
            session.releasing = false;
        }
    }

    /// Whether any client watches the chat of the session at `session_uri`.
    fn session_watched(&self, session_uri: &str) -> bool {
        self.sessions
            .get(session_uri)
            .is_some_and(|session| self.watched(&session.chat))
    }

    /// Whether any client is subscribed to `chat_uri`, and so can answer the
    /// questions asked in it.
    fn watched(&self, chat_uri: &str) -> bool {
        self.peers
            .values()
            .any(|peer| peer.subscriptions.contains(chat_uri))
    }

    /// Opens `question` in the chat as a tool call waiting for confirmation,
    /// with the agent's options. Returns whether it was opened: a question
    /// from outside the active turn is denied at once.
    fn open_question(
        &mut self,
        session_uri: &str,
        chat_uri: &str,
        turn_id: String,
        question: Question,
        reply: oneshot::Sender<Decision>,
    ) -> bool {
        let in_turn = self
            .chats
            .get(chat_uri)
            .and_then(|chat| chat.active_turn.as_ref())
            .is_some_and(|turn| turn.id == turn_id);
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return false;
        };
        if !in_turn || session.questions.contains_key(&question.tool_call_id) {
            let _ = reply.send(Decision::deny());
            return false;
        }
        // Text the agent writes after the question goes below it.
        session.open_part = None;
        let Question {
            tool_call_id,
            tool_name,
            prompt,
            options,
            default_option_id,
            tool_input,
            edits,
        } = question;
        let display = if prompt.subtitle.is_empty() {
            prompt.title.clone()
        } else {
            prompt.subtitle.clone()
        };
        // In the agent's order; which one to start on, and whether each
        // option is once or always, travel in `_meta`, as AHP has no field for
        // either: a client relaying the question (`otto-agents acp`) must not
        // show an "always" as a "once".
        let confirmation_options = options
            .iter()
            .map(|option| ConfirmationOption {
                id: option.id.clone(),
                label: option.label.clone(),
                kind: if option.allow() {
                    ConfirmationOptionKind::Approve
                } else {
                    ConfirmationOptionKind::Deny
                },
                group: None,
            })
            .collect();
        let meta = question_meta(default_option_id, &options);
        let tool_input = tool_input.map(|input| ToolInput::Inline(input.to_string()));
        let edits = (!edits.is_empty()).then(|| serde_json::Value::Array(edits));
        let title = prompt.title.clone();
        session.questions.insert(
            tool_call_id.clone(),
            Pending {
                turn_id: turn_id.clone(),
                reply,
                prompt,
                display: display.clone(),
                options,
                escalated: false,
            },
        );

        let start = StateAction::ChatToolCallStart(ChatToolCallStartAction {
            turn_id: turn_id.clone(),
            tool_call_id: tool_call_id.clone(),
            meta: None,
            tool_name,
            display_name: display.clone(),
            intention: None,
            contributor: None,
        });
        self.apply(chat_uri, start, None);
        let ready = StateAction::ChatToolCallReady(ChatToolCallReadyAction {
            turn_id,
            tool_call_id,
            meta,
            contributor: None,
            intention: None,
            invocation_message: StringOrMarkdown::Plain(display),
            tool_input,
            confirmation_title: Some(StringOrMarkdown::Plain(title)),
            risk_assessment: None,
            edits,
            editable: None,
            confirmed: None,
            options: Some(confirmation_options),
        });
        self.apply(chat_uri, ready, None);
        true
    }

    fn check_confirmation(
        &self,
        session_uri: &str,
        action: &ChatToolCallConfirmedAction,
    ) -> Result<(), &'static str> {
        let pending = self
            .sessions
            .get(session_uri)
            .and_then(|session| session.questions.get(&action.tool_call_id));
        match pending {
            Some(pending) if pending.turn_id == action.turn_id => Ok(()),
            _ => Err("the tool call is not pending confirmation"),
        }
    }

    /// Applies a confirmation and hands the decision to the agent. The first
    /// answer wins: a question already answered is left alone.
    fn confirm(
        &mut self,
        session_uri: &str,
        chat_uri: &str,
        action: ChatToolCallConfirmedAction,
        origin: Option<ActionOrigin>,
    ) {
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        let Some(pending) = session.questions.remove(&action.tool_call_id) else {
            return;
        };
        if pending.escalated {
            self.withdrawals
                .push(dialog_cookie(session_uri, &action.tool_call_id));
        }
        let option_id = action.selected_option_id.clone().filter(|id| {
            pending
                .options
                .iter()
                .any(|option| option.id == *id && option.allow() == action.approved)
        });
        if action.approved {
            session
                .tools
                .insert(action.tool_call_id.clone(), pending.display.clone());
        }
        tracing::info!(
            tool_call = %action.tool_call_id,
            approved = action.approved,
            from_client = origin.is_some(),
            "permission question answered"
        );
        let decision = if action.approved {
            Decision::Approve(option_id)
        } else {
            Decision::Deny(option_id)
        };
        self.apply(chat_uri, StateAction::ChatToolCallConfirmed(action), origin);
        let _ = pending.reply.send(decision);
    }

    /// Answers a question with what the user said in a dialog, unless it has
    /// been answered already. `picked` is the option picked among the agent's
    /// answers, when the dialog offered a choice; without one, the narrowest
    /// option of the decision is taken.
    fn answer_from_dialog(
        &mut self,
        session_uri: &str,
        tool_call_id: &str,
        granted: bool,
        picked: Option<String>,
    ) {
        // The dialog answered, so it has closed itself: nothing to take down.
        if let Some(pending) = self
            .sessions
            .get_mut(session_uri)
            .and_then(|session| session.questions.get_mut(tool_call_id))
        {
            pending.escalated = false;
        }
        let Some(session) = self.sessions.get(session_uri) else {
            return;
        };
        let Some(pending) = session.questions.get(tool_call_id) else {
            return;
        };
        let chat_uri = session.chat.clone();
        let action = ChatToolCallConfirmedAction {
            turn_id: pending.turn_id.clone(),
            tool_call_id: tool_call_id.to_owned(),
            meta: None,
            approved: granted,
            confirmed: granted.then_some(ToolCallConfirmationReason::UserAction),
            reason: (!granted).then_some(ToolCallCancellationReason::Denied),
            edited_tool_input: None,
            user_suggestion: None,
            reason_message: None,
            selected_option_id: picked
                .filter(|id| {
                    pending
                        .options
                        .iter()
                        .any(|option| option.id == *id && option.allow() == granted)
                })
                .or_else(|| {
                    dialog::default_option(&pending.options, Some(granted), false)
                        .map(|option| option.id.clone())
                }),
        };
        self.confirm(session_uri, &chat_uri, action, None);
        self.sync_summaries(session_uri);
        self.touch(session_uri);
    }

    /// Marks a permission question as no longer put to the user in a dialog,
    /// so it is again when nobody watches it.
    fn unescalate(&mut self, session_uri: &str, tool_call_id: &str) {
        if let Some(pending) = self
            .sessions
            .get_mut(session_uri)
            .and_then(|session| session.questions.get_mut(tool_call_id))
        {
            pending.escalated = false;
        }
    }

    /// Like [`HostState::unescalate`], for an input request.
    fn unescalate_input(&mut self, session_uri: &str, request_id: &str) {
        if let Some(pending) = self
            .sessions
            .get_mut(session_uri)
            .and_then(|session| session.inputs.get_mut(request_id))
        {
            pending.escalated = false;
        }
    }

    /// The unresolved input request `request_id` in the chat's active turn,
    /// with the answers given so far.
    fn input_request(&self, chat_uri: &str, request_id: &str) -> Option<&ChatInputRequest> {
        let turn = self.chats.get(chat_uri)?.active_turn.as_ref()?;
        turn.response_parts.iter().find_map(|part| match part {
            ResponsePart::InputRequest(input)
                if input.response.is_none() && input.request.id == request_id =>
            {
                Some(&input.request)
            }
            _ => None,
        })
    }

    /// Opens a turn the agent started on a prompt Otto did not send, such as
    /// one typed in its terminal, unless a turn is already under way.
    fn start_outside_turn(
        &mut self,
        session_uri: &str,
        chat_uri: &str,
        turn_id: String,
        prompt: String,
    ) {
        let busy = self
            .chats
            .get(chat_uri)
            .is_some_and(|chat| chat.active_turn.is_some());
        if busy {
            return;
        }
        self.mark_written(session_uri);
        if let Some(session) = self.sessions.get_mut(session_uri) {
            session.open_part = None;
        }
        self.apply(
            chat_uri,
            StateAction::ChatTurnStarted(ChatTurnStartedAction {
                turn_id,
                started_at: now(),
                message: Message {
                    text: prompt,
                    origin: MessageOrigin {
                        kind: MessageKind::User,
                    },
                    attachments: None,
                    model: None,
                    agent: None,
                    meta: None,
                },
                queued_message_id: None,
                meta: None,
            }),
            None,
        );
    }

    /// Opens `request` in the chat's active turn and in the session's
    /// `inputNeeded`. Returns whether it was opened: a request from outside
    /// the active turn is declined at once.
    fn open_input(
        &mut self,
        session_uri: &str,
        chat_uri: &str,
        turn_id: String,
        request: ChatInputRequest,
        reply: oneshot::Sender<InputAnswer>,
    ) -> bool {
        let in_turn = self
            .chats
            .get(chat_uri)
            .and_then(|chat| chat.active_turn.as_ref())
            .is_some_and(|turn| turn.id == turn_id);
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return false;
        };
        if !in_turn || session.inputs.contains_key(&request.id) {
            let _ = reply.send(InputAnswer::decline());
            return false;
        }
        // Text the agent writes after the question goes below it.
        session.open_part = None;
        tracing::info!(
            session_uri,
            request_id = %request.id,
            questions = request.questions.as_ref().map_or(0, Vec::len),
            "the agent asks a question"
        );
        let request_id = request.id.clone();
        session.inputs.insert(
            request_id.clone(),
            PendingInput {
                turn_id,
                reply,
                escalated: false,
                touched: std::time::Instant::now(),
            },
        );
        let requested = StateAction::ChatInputRequested(ChatInputRequestedAction { request });
        self.apply(chat_uri, requested, None);
        self.mirror_input(session_uri, chat_uri, &request_id);
        true
    }

    /// Copies the input request, as the chat has it now, into the session's
    /// `inputNeeded`, so a client watching only the session sees it too.
    fn mirror_input(&mut self, session_uri: &str, chat_uri: &str, request_id: &str) {
        let Some(request) = self.input_request(chat_uri, request_id).cloned() else {
            return;
        };
        let set = StateAction::SessionInputNeededSet(Box::new(SessionInputNeededSetAction {
            request: SessionInputRequest::ChatInput(SessionChatInputRequest {
                id: request_id.to_owned(),
                chat: chat_uri.to_owned(),
                request,
            }),
        }));
        self.apply(session_uri, set, None);
    }

    fn check_answer(
        &self,
        session_uri: &str,
        chat_uri: &str,
        action: &ChatInputAnswerChangedAction,
    ) -> Result<(), &'static str> {
        let request = self.pending_input(session_uri, chat_uri, &action.request_id)?;
        let question = request
            .questions
            .iter()
            .flatten()
            .find(|question| elicitation::question_id(question) == Some(&action.question_id))
            .ok_or("the input request has no such question")?;
        match &action.answer {
            Some(answer) if !elicitation::answer_fits(question, answer) => {
                Err("the answer does not fit the question")
            }
            _ => Ok(()),
        }
    }

    fn check_completion(
        &self,
        session_uri: &str,
        chat_uri: &str,
        action: &ChatInputCompletedAction,
    ) -> Result<(), &'static str> {
        let request = self.pending_input(session_uri, chat_uri, &action.request_id)?;
        let answers = merged_answers(request, action.answers.as_ref());
        for question in request.questions.iter().flatten() {
            let Some(id) = elicitation::question_id(question) else {
                continue;
            };
            if let Some(answer) = answers.get(id)
                && !elicitation::answer_fits(question, answer)
            {
                return Err("an answer does not fit its question");
            }
            let submitted = matches!(answers.get(id), Some(ChatInputAnswer::Submitted(_)));
            if action.response == ChatInputResponseKind::Accept
                && elicitation::is_required(question)
                && !submitted
            {
                return Err("a required question has no submitted answer");
            }
        }
        Ok(())
    }

    /// The unresolved input request `request_id`, when the host is waiting on
    /// it in the chat's active turn.
    fn pending_input(
        &self,
        session_uri: &str,
        chat_uri: &str,
        request_id: &str,
    ) -> Result<&ChatInputRequest, &'static str> {
        let waiting = self
            .sessions
            .get(session_uri)
            .is_some_and(|session| session.inputs.contains_key(request_id));
        match self.input_request(chat_uri, request_id) {
            Some(request) if waiting => Ok(request),
            _ => Err("no input request with this id is waiting for an answer"),
        }
    }

    /// Applies a completion and hands the answer to the agent. The first
    /// answer wins: a request already answered is left alone.
    fn complete_input(
        &mut self,
        session_uri: &str,
        chat_uri: &str,
        action: ChatInputCompletedAction,
        origin: Option<ActionOrigin>,
    ) {
        let request_id = action.request_id.clone();
        let Some(pending) = self
            .sessions
            .get_mut(session_uri)
            .and_then(|session| session.inputs.remove(&request_id))
        else {
            return;
        };
        self.withdraw_dialog(session_uri, &request_id, pending.escalated);
        let answers = self
            .input_request(chat_uri, &request_id)
            .map(|request| merged_answers(request, action.answers.as_ref()))
            .unwrap_or_default();
        tracing::info!(
            request_id,
            response = ?action.response,
            from_client = origin.is_some(),
            "input request answered"
        );
        let answer = InputAnswer {
            response: action.response,
            answers,
        };
        self.apply(chat_uri, StateAction::ChatInputCompleted(action), origin);
        let removed = StateAction::SessionInputNeededRemoved(SessionInputNeededRemovedAction {
            id: request_id,
        });
        self.apply(session_uri, removed, None);
        let _ = pending.reply.send(answer);
    }

    /// Takes down a permission question or input request the agent no longer
    /// waits on: the tool call is skipped, the input request cancelled.
    fn withdraw_request(&mut self, session_uri: &str, chat_uri: &str, id: &str) {
        let question = self
            .sessions
            .get_mut(session_uri)
            .and_then(|session| session.questions.remove(id));
        if let Some(pending) = question {
            if pending.escalated {
                self.withdrawals.push(dialog_cookie(session_uri, id));
            }
            tracing::info!(tool_call = %id, "permission question withdrawn");
            let skipped = StateAction::ChatToolCallConfirmed(ChatToolCallConfirmedAction {
                turn_id: pending.turn_id.clone(),
                tool_call_id: id.to_owned(),
                meta: None,
                approved: false,
                confirmed: None,
                reason: Some(ToolCallCancellationReason::Skipped),
                edited_tool_input: None,
                user_suggestion: None,
                reason_message: None,
                selected_option_id: None,
            });
            self.apply(chat_uri, skipped, None);
            let _ = pending.reply.send(Decision::Cancelled);
            return;
        }
        let waiting = self
            .sessions
            .get(session_uri)
            .is_some_and(|session| session.inputs.contains_key(id));
        if waiting {
            tracing::info!(request_id = %id, "input request withdrawn");
            let cancelled = ChatInputCompletedAction {
                request_id: id.to_owned(),
                response: ChatInputResponseKind::Cancel,
                answers: None,
            };
            self.complete_input(session_uri, chat_uri, cancelled, None);
        }
    }

    /// Lets go of the questions `turn_id` left unanswered: permission requests
    /// and input requests are both cancelled, not refused.
    fn drop_turn_requests(&mut self, session_uri: &str, turn_id: &str) {
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        let questions: Vec<String> = session
            .questions
            .iter()
            .filter(|(_, pending)| pending.turn_id == turn_id)
            .map(|(id, _)| id.clone())
            .collect();
        let mut withdraw: Vec<(String, bool)> = Vec::new();
        for id in questions {
            if let Some(pending) = session.questions.remove(&id) {
                withdraw.push((id, pending.escalated));
                let _ = pending.reply.send(Decision::Cancelled);
            }
        }
        for (id, escalated) in withdraw {
            if escalated {
                self.withdrawals.push(dialog_cookie(session_uri, &id));
            }
        }
        let dropped: Vec<String> = session
            .inputs
            .iter()
            .filter(|(_, pending)| pending.turn_id == turn_id)
            .map(|(id, _)| id.clone())
            .collect();
        for id in dropped {
            if let Some(pending) = self
                .sessions
                .get_mut(session_uri)
                .and_then(|session| session.inputs.remove(&id))
            {
                self.withdraw_dialog(session_uri, &id, pending.escalated);
                let _ = pending.reply.send(InputAnswer {
                    response: ChatInputResponseKind::Cancel,
                    answers: HashMap::new(),
                });
            }
            let removed =
                StateAction::SessionInputNeededRemoved(SessionInputNeededRemovedAction { id });
            self.apply(session_uri, removed, None);
        }
    }

    /// Shows a tool call the agent runs without asking, running until it
    /// finishes. Only in the active turn, and only once.
    #[allow(clippy::too_many_arguments)]
    fn start_tool(
        &mut self,
        session_uri: &str,
        chat_uri: &str,
        turn_id: String,
        tool_call_id: String,
        tool_name: String,
        title: String,
        input: Option<String>,
    ) {
        let in_turn = self
            .chats
            .get(chat_uri)
            .and_then(|chat| chat.active_turn.as_ref())
            .is_some_and(|turn| turn.id == turn_id);
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        if !in_turn
            || session.questions.contains_key(&tool_call_id)
            || session.tools.contains_key(&tool_call_id)
        {
            return;
        }
        // Text the agent writes after the tool goes below it.
        session.open_part = None;
        session.tools.insert(tool_call_id.clone(), title.clone());
        let start = StateAction::ChatToolCallStart(ChatToolCallStartAction {
            turn_id: turn_id.clone(),
            tool_call_id: tool_call_id.clone(),
            meta: None,
            tool_name,
            display_name: title.clone(),
            intention: None,
            contributor: None,
        });
        self.apply(chat_uri, start, None);
        let ready = StateAction::ChatToolCallReady(ChatToolCallReadyAction {
            turn_id,
            tool_call_id,
            meta: None,
            contributor: None,
            intention: None,
            invocation_message: StringOrMarkdown::Plain(title),
            tool_input: input.map(ToolInput::Inline),
            confirmation_title: None,
            risk_assessment: None,
            edits: None,
            editable: None,
            confirmed: Some(ToolCallConfirmationReason::NotNeeded),
            options: None,
        });
        self.apply(chat_uri, ready, None);
    }

    /// Completes a tool call that is running, once the agent says it is done.
    fn finish_tool(
        &mut self,
        session_uri: &str,
        chat_uri: &str,
        turn_id: String,
        tool_call_id: &str,
        success: bool,
    ) {
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        let Some(display) = session.tools.remove(tool_call_id) else {
            return;
        };
        session.open_part = None;
        let complete = StateAction::ChatToolCallComplete(ChatToolCallCompleteAction {
            turn_id,
            tool_call_id: tool_call_id.to_owned(),
            meta: None,
            result: ToolCallResult {
                success,
                past_tense_message: StringOrMarkdown::Plain(display),
                content: None,
                structured_content: None,
                error: None,
            },
            requires_result_confirmation: None,
        });
        self.apply(chat_uri, complete, None);
    }

    fn send(&self, conn: ConnId, message: Outgoing) {
        if let Some(peer) = self.peers.get(&conn) {
            let _ = peer.outbox.send(message);
        }
    }

    fn broadcast(&self, channel: &str, method: &str, params: &impl Serialize) {
        let params = match serde_json::to_value(params) {
            Ok(params) => params,
            Err(err) => return tracing::error!(method, "could not serialize params: {err}"),
        };
        let message = json!({ "jsonrpc": "2.0", "method": method, "params": params });
        for peer in self.peers.values() {
            if peer.subscriptions.contains(channel) {
                let _ = peer.outbox.send(Outgoing::Message(message.clone()));
            }
        }
    }

    /// Reduces `action` into its channel's state and broadcasts it.
    fn apply(&mut self, channel: &str, action: StateAction, origin: Option<ActionOrigin>) {
        let outcome = if channel == ROOT_RESOURCE_URI {
            apply_action_to_root(&mut self.root, &action)
        } else if let Some(session) = self.sessions.get_mut(channel) {
            apply_action_to_session(&mut session.state, &action)
        } else if let Some(chat) = self.chats.get_mut(channel) {
            apply_action_to_chat(chat, &action)
        } else {
            return tracing::warn!(channel, "dropping an action for an unknown channel");
        };
        if !matches!(outcome, ReduceOutcome::Applied | ReduceOutcome::NoOp) {
            return tracing::error!(
                channel,
                ?outcome,
                "the host produced an action its reducer refuses"
            );
        }
        self.server_seq += 1;
        if self.unsaved.is_some() {
            let session_uri = if self.sessions.contains_key(channel) {
                Some(channel.to_owned())
            } else {
                self.chat_sessions.get(channel).cloned()
            };
            if let Some(session_uri) = session_uri {
                self.mark_unsaved(&session_uri);
            }
        }
        let envelope = ActionEnvelope {
            channel: channel.to_owned(),
            action,
            server_seq: self.server_seq,
            origin,
            rejection_reason: None,
        };
        self.broadcast(channel, "action", &envelope);
    }

    /// Echoes a client action back to its sender, unapplied.
    fn reject(
        &self,
        conn: ConnId,
        channel: String,
        action: StateAction,
        origin: ActionOrigin,
        reason: &str,
    ) {
        let envelope = ActionEnvelope {
            channel,
            action,
            server_seq: self.server_seq,
            origin: Some(origin),
            rejection_reason: Some(reason.to_owned()),
        };
        let message = json!({ "jsonrpc": "2.0", "method": "action", "params": envelope });
        self.send(conn, Outgoing::Message(message));
    }

    /// Hands `command` to the session's agent. With no agent running — a
    /// session restored from the store, or one whose agent has exited — the
    /// agent is started first, so the session carries on.
    fn send_command(&mut self, session_uri: &str, command: SessionCommand) {
        let Some(session) = self.sessions.get(session_uri) else {
            return;
        };
        let command = match &session.commands {
            Some(commands) => match commands.send(command) {
                Ok(()) => return,
                Err(unsent) => unsent.0,
            },
            None => command,
        };
        // With no agent running, there is nothing to cancel.
        if matches!(command, SessionCommand::Cancel { .. }) {
            return;
        }
        tracing::info!(session_uri, "starting the agent to carry the session on");
        self.launch(session_uri);
        if let Some(commands) = self
            .sessions
            .get(session_uri)
            .and_then(|session| session.commands.as_ref())
        {
            let _ = commands.send(command);
        }
    }

    /// Applies `chat/turnStarted` and hands the prompt to the agent.
    fn start_turn(
        &mut self,
        session_uri: &str,
        action: ChatTurnStartedAction,
        origin: Option<ActionOrigin>,
    ) {
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        session.open_part = None;
        let chat_uri = session.chat.clone();
        // Nothing typed: the session is named for what was attached.
        let title_from = if action.message.text.trim().is_empty() {
            attachments(&action.message)
                .iter()
                .map(|attachment| attachment.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            action.message.text.clone()
        };
        self.title_from_prompt(session_uri, &title_from);
        let remote = remote_origin(&action.message);
        let attached = shared(&action.message);
        if let Some(session) = self.sessions.get_mut(session_uri) {
            for attachment in &attached {
                if !session.attached.contains(attachment) {
                    session.attached.push(attachment.clone());
                }
            }
        }
        if let Some(via) = &remote {
            self.mark_remote(session_uri, via);
        }
        let prompt = SessionCommand::Prompt {
            turn_id: action.turn_id.clone(),
            text: action.message.text.clone(),
            attachments: attached,
            remote,
        };
        self.apply(&chat_uri, StateAction::ChatTurnStarted(action), origin);
        self.mark_written(session_uri);
        self.send_command(session_uri, prompt);
    }

    /// Only queued messages are supported; steering needs an agent that can
    /// take input mid-turn. A message needs something to ask: its text, or
    /// what is attached to it on its own.
    fn check_queued(action: &ChatPendingMessageSetAction) -> Result<(), &'static str> {
        match action.kind {
            PendingMessageKind::Steering => Err("this host does not support steering messages yet"),
            PendingMessageKind::Queued
                if action.message.text.trim().is_empty()
                    && attachments(&action.message).is_empty() =>
            {
                Err("a queued message needs text or an attachment")
            }
            PendingMessageKind::Queued => Ok(()),
        }
    }

    /// Starts the first queued message once the chat can take a turn, in the
    /// two steps the chat spec prescribes: `chat/pendingMessageRemoved`, then
    /// `chat/turnStarted` carrying the message's id.
    ///
    /// This is what lets a client hand over a request and leave before the
    /// agent is even up.
    fn start_next_queued(&mut self, session_uri: &str) {
        let Some(chat_uri) = self.sessions.get(session_uri).map(|s| s.chat.clone()) else {
            return;
        };
        if self.check_turn_start(session_uri, &chat_uri).is_err() {
            return;
        }
        // A session handed to its terminal takes no more turns here.
        if self.sessions.get(session_uri).is_some_and(|s| s.releasing) {
            return;
        }
        let Some(next) = self
            .chats
            .get(&chat_uri)
            .and_then(|chat| chat.queued_messages.as_ref())
            .and_then(|queue| queue.first())
            .cloned()
        else {
            return;
        };
        let removed = StateAction::ChatPendingMessageRemoved(ChatPendingMessageRemovedAction {
            kind: PendingMessageKind::Queued,
            id: next.id.clone(),
        });
        self.apply(&chat_uri, removed, None);
        let started = ChatTurnStartedAction {
            turn_id: uuid::Uuid::new_v4().to_string(),
            started_at: now(),
            message: next.message,
            queued_message_id: Some(next.id),
            meta: None,
        };
        self.start_turn(session_uri, started, None);
    }

    fn initialize(
        &mut self,
        conn: &mut Connection,
        params: InitializeParams,
    ) -> Result<Value, RpcError> {
        if conn.client_id.is_some() {
            return Err(RpcError::invalid_request(
                "connection is already initialized",
            ));
        }
        let Some(protocol_version) = params
            .protocol_versions
            .iter()
            .find(|offered| SUPPORTED_PROTOCOL_VERSIONS.contains(&offered.as_str()))
            .cloned()
        else {
            // The versioning spec requires closing the connection after this error.
            conn.close_requested = true;
            return Err(RpcError::new(
                ahp_error_codes::UNSUPPORTED_PROTOCOL_VERSION,
                "no mutually supported protocol version",
            )
            .with_data(json!({ "supportedVersions": SUPPORTED_PROTOCOL_VERSIONS })));
        };
        conn.client_id = Some(params.client_id);

        let mut snapshots = Vec::new();
        for channel in params.initial_subscriptions.unwrap_or_default() {
            match self.snapshot(&channel) {
                Some(snapshot) => {
                    snapshots.push(snapshot);
                    self.add_subscription(conn.id, channel);
                }
                None => tracing::warn!(%channel, "skipping unknown initial subscription"),
            }
        }

        to_result(&InitializeResult {
            protocol_version,
            server_seq: self.server_seq as i64,
            server_info: Some(Implementation {
                name: env!("CARGO_PKG_NAME").into(),
                version: Some(env!("CARGO_PKG_VERSION").into()),
                title: None,
            }),
            meta: None,
            snapshots,
            default_directory: crate::xdg::home().map(|home| uri::from_path(&home)),
            completion_trigger_characters: None,
            terminal_command_prefix: None,
            telemetry: None,
            automations: None,
        })
    }

    fn subscribe(&mut self, conn: &Connection, params: SubscribeParams) -> Result<Value, RpcError> {
        let snapshot = self.snapshot(&params.channel).ok_or_else(|| {
            RpcError::new(
                ahp_error_codes::NOT_FOUND,
                format!("unknown channel: {}", params.channel),
            )
        })?;
        self.add_subscription(conn.id, params.channel.clone());
        self.load_for(&params.channel);
        to_result(&SubscribeResult {
            snapshot: Some(snapshot),
        })
    }

    /// Opening a chat starts its agent when it is not running and has a
    /// session of its own to take up: the turns are the agent's, and come
    /// back through `session/load`, so the chat stays empty until it does.
    fn load_for(&mut self, channel: &str) {
        let Some(session_uri) = self.chat_sessions.get(channel).cloned() else {
            return;
        };
        let Some(session) = self.sessions.get(&session_uri) else {
            return;
        };
        if agent_running(session) || session.agent_session.is_none() {
            return;
        }
        tracing::info!(session_uri, "starting the agent to load its history");
        self.launch(&session_uri);
        self.set_loading(&session_uri, true);
        self.touch(&session_uri);
    }

    /// Says in the session's `_meta`, as `otto.loading`, whether its history
    /// is on its way from the agent, so a client can show that the empty
    /// chat is not the whole story yet.
    fn set_loading(&mut self, session_uri: &str, loading: bool) {
        let Some(session) = self.sessions.get(session_uri) else {
            return;
        };
        let meta = session.state.meta.clone().unwrap_or_default();
        let was = meta
            .get("otto")
            .and_then(|otto| otto.get("loading"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if was == loading {
            return;
        }
        let value = loading.then_some(Value::Bool(true));
        let meta = with_otto_meta(Some(meta), "loading", value);
        let changed = StateAction::SessionMetaChanged(SessionMetaChangedAction { meta });
        self.apply(session_uri, changed, None);
    }

    /// Publishes the agent's modes in the session's `_meta`, as `otto.modes`:
    /// `current`, the id of the one it is in, and `available`, its list of
    /// `{id, name, description}` in the agent's order. Kept in the session's
    /// record, so a client sees them before the agent is started again.
    fn set_modes(&mut self, session_uri: &str, current: &str, available: &[Mode]) {
        let Some(session) = self.sessions.get(session_uri) else {
            return;
        };
        let modes = json!({
            "current": current,
            "available": available
                .iter()
                .map(|mode| json!({
                    "id": mode.id,
                    "name": mode.name,
                    "description": mode.description,
                }))
                .collect::<Vec<_>>(),
        });
        let meta = with_otto_meta(session.state.meta.clone(), "modes", Some(modes));
        if meta == session.state.meta {
            return;
        }
        let changed = StateAction::SessionMetaChanged(SessionMetaChangedAction { meta });
        self.apply(session_uri, changed, None);
        self.mark_unsaved(session_uri);
    }

    /// Keeps what a client asked to keep with the session: the keys of its
    /// `_meta.otto` in [`CLIENT_META`], each set, or cleared when it is not
    /// there. Everything else in the session's `_meta` is the service's, and
    /// stays as it is. Stored with the session, so it is there when the
    /// session is opened again.
    /// Marks the session read or unread, and says so on its channel.
    fn set_read(&mut self, session_uri: &str, read: bool, origin: Option<ActionOrigin>) {
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        if session.unread != read {
            return;
        }
        session.unread = !read;
        let changed =
            StateAction::SessionIsReadChanged(SessionIsReadChangedAction { is_read: read });
        self.apply(session_uri, changed, origin);
    }

    fn set_client_meta(
        &mut self,
        session_uri: &str,
        meta: Option<&JsonObject>,
        origin: ActionOrigin,
    ) {
        let Some(session) = self.sessions.get(session_uri) else {
            return;
        };
        let asked = meta
            .and_then(|meta| meta.get("otto"))
            .and_then(Value::as_object);
        let mut merged = session.state.meta.clone();
        for key in CLIENT_META {
            let value = asked.and_then(|otto| otto.get(*key)).cloned();
            merged = with_otto_meta(merged, key, value);
        }
        if merged == session.state.meta {
            return;
        }
        let changed = StateAction::SessionMetaChanged(SessionMetaChangedAction { meta: merged });
        self.apply(session_uri, changed, Some(origin));
        self.mark_unsaved(session_uri);
    }

    /// Says in the session's `_meta`, as `otto.remote`, which chat app it was
    /// last written to from, so lists can tell it from the desktop's own.
    fn mark_remote(&mut self, session_uri: &str, via: &str) {
        let Some(session) = self.sessions.get(session_uri) else {
            return;
        };
        let meta = with_otto_meta(session.state.meta.clone(), "remote", Some(json!(via)));
        if meta == session.state.meta {
            return;
        }
        let changed = StateAction::SessionMetaChanged(SessionMetaChangedAction { meta });
        self.apply(session_uri, changed, None);
        self.mark_unsaved(session_uri);
    }

    fn add_subscription(&mut self, conn: ConnId, channel: String) {
        if let Some(peer) = self.peers.get_mut(&conn) {
            peer.subscriptions.insert(channel);
        }
    }

    fn snapshot(&self, channel: &str) -> Option<Snapshot> {
        let state = if channel == ROOT_RESOURCE_URI {
            SnapshotState::Root(Box::new(self.root.clone()))
        } else if let Some(session) = self.sessions.get(channel) {
            SnapshotState::Session(Box::new(session.state.clone()))
        } else {
            SnapshotState::Chat(Box::new(self.chats.get(channel)?.clone()))
        };
        Some(Snapshot {
            resource: channel.to_owned(),
            state,
            from_seq: self.server_seq as i64,
        })
    }

    fn list_sessions(&self) -> ListSessionsResult {
        let mut items: Vec<SessionSummary> = self
            .sessions
            .iter()
            .map(|(uri, session)| self.summary(uri, session))
            .collect();
        items.sort_by(|a, b| b.modified_at.cmp(&a.modified_at));
        ListSessionsResult {
            next_cursor: None,
            items,
        }
    }

    /// The session's catalogue entry. Status and modification time come from
    /// its chat, since a single-chat session's aggregates are its chat's values.
    /// `_meta` carries the session's own, so a client listing the sessions can
    /// open one in a terminal without subscribing to it first.
    fn summary(&self, uri: &str, session: &Session) -> SessionSummary {
        let chat = self.chats.get(&session.chat);
        SessionSummary {
            provider: session.state.provider.clone(),
            title: session.state.title.clone(),
            status: shown_status(
                chat.map_or(session.state.status, |chat| chat.status),
                session,
            ),
            activity: None,
            origin: None,
            project: None,
            working_directories: session.state.working_directories.clone(),
            annotations: None,
            resource: uri.to_owned(),
            created_at: session.created_at.clone(),
            modified_at: chat.map_or_else(
                || session.created_at.clone(),
                |chat| chat.modified_at.clone(),
            ),
            changes: None,
            meta: self.summary_meta(session),
        }
    }

    /// The session's own `_meta`, with `otto.running` added when the backend
    /// says whether sessions run: `false` for one only kept to be taken up
    /// again.
    fn summary_meta(&self, session: &Session) -> Option<serde_json::Map<String, Value>> {
        if !self.backend.reports_running() {
            return session.state.meta.clone();
        }
        let mut meta = session.state.meta.clone().unwrap_or_default();
        let otto = meta
            .entry("otto")
            .or_insert_with(|| Value::Object(serde_json::Map::new()));
        if let Value::Object(otto) = otto {
            otto.insert("running".into(), Value::Bool(session.running));
        }
        Some(meta)
    }

    fn check_turn_start(&self, session_uri: &str, chat_uri: &str) -> Result<(), &'static str> {
        let ready = self
            .sessions
            .get(session_uri)
            .is_some_and(|s| matches!(s.state.lifecycle, SessionLifecycle::Ready));
        if !ready {
            return Err("the session is not ready");
        }
        if self
            .chats
            .get(chat_uri)
            .is_some_and(|c| c.active_turn.is_some())
        {
            return Err("a turn is already in progress");
        }
        Ok(())
    }

    fn check_turn_cancel(&self, chat_uri: &str, turn_id: &str) -> Result<(), &'static str> {
        let active = self
            .chats
            .get(chat_uri)
            .and_then(|chat| chat.active_turn.as_ref())
            .is_some_and(|turn| turn.id == turn_id);
        if active {
            Ok(())
        } else {
            Err("no active turn with this id")
        }
    }

    /// Titles each session of `agent_session` as its agent calls it.
    fn retitle(&mut self, agent_session: &str, title: &str) {
        let title = title_of(title);
        if title.is_empty() {
            return;
        }
        let uris: Vec<String> = self
            .sessions
            .iter()
            .filter(|(_, session)| {
                session.agent_session.as_deref() == Some(agent_session)
                    && session.state.title != title
            })
            .map(|(uri, _)| uri.clone())
            .collect();
        for uri in uris {
            let action = StateAction::SessionTitleChanged(SessionTitleChangedAction {
                title: title.clone(),
            });
            self.apply(&uri, action, None);
            self.sync_summaries(&uri);
        }
    }

    /// Titles an untitled session after the first line of its first prompt.
    fn title_from_prompt(&mut self, session_uri: &str, prompt: &str) {
        if !self
            .sessions
            .get(session_uri)
            .is_some_and(|s| s.state.title.is_empty())
        {
            return;
        }
        let title = title_of(prompt);
        if !title.is_empty() {
            let action = StateAction::SessionTitleChanged(SessionTitleChangedAction { title });
            self.apply(session_uri, action, None);
        }
    }

    fn stream(
        &mut self,
        session_uri: &str,
        chat_uri: &str,
        turn_id: String,
        kind: PartKind,
        text: String,
    ) {
        let in_turn = self
            .chats
            .get(chat_uri)
            .and_then(|chat| chat.active_turn.as_ref())
            .is_some_and(|turn| turn.id == turn_id);
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        if !in_turn || text.is_empty() {
            return;
        }
        let open = session
            .open_part
            .as_ref()
            .filter(|part| part.kind == kind)
            .map(|part| part.id.clone());
        let action = match (open, kind) {
            (Some(part_id), PartKind::Markdown) => StateAction::ChatDelta(ChatDeltaAction {
                turn_id,
                part_id,
                content: text,
                meta: None,
            }),
            (Some(part_id), PartKind::Reasoning) => {
                StateAction::ChatReasoning(ChatReasoningAction {
                    turn_id,
                    part_id,
                    content: text,
                    meta: None,
                })
            }
            (None, kind) => {
                let id = uuid::Uuid::new_v4().to_string();
                session.open_part = Some(OpenPart {
                    kind,
                    id: id.clone(),
                });
                let part = match kind {
                    PartKind::Markdown => {
                        ResponsePart::Markdown(MarkdownResponsePart { id, content: text })
                    }
                    PartKind::Reasoning => {
                        ResponsePart::Reasoning(ReasoningResponsePart { id, content: text })
                    }
                };
                StateAction::ChatResponsePart(ChatResponsePartAction {
                    turn_id,
                    part,
                    meta: None,
                })
            }
        };
        self.apply(chat_uri, action, None);
    }

    /// Puts a picture the agent sent into the turn, as a reference to the file
    /// it was written to.
    ///
    /// The picture closes whatever part was open, so words that follow it start
    /// a part of their own: the answer then reads in the order the agent said
    /// it, rather than with the pictures collected at the end.
    fn share_image(
        &mut self,
        session_uri: &str,
        chat_uri: &str,
        turn_id: String,
        image: &SharedImage,
    ) {
        let in_turn = self
            .chats
            .get(chat_uri)
            .and_then(|chat| chat.active_turn.as_ref())
            .is_some_and(|turn| turn.id == turn_id);
        let Some(session) = self.sessions.get_mut(session_uri) else {
            return;
        };
        if !in_turn {
            return;
        }
        session.open_part = None;
        let action = StateAction::ChatResponsePart(ChatResponsePartAction {
            turn_id,
            part: image_part(image),
            meta: None,
        });
        self.apply(chat_uri, action, None);
    }

    /// Rebuilds a chat from the history its agent replayed: the turns it had
    /// are dropped and the replayed ones put in their place, so a session
    /// opened here shows what the agent itself has, including turns made in a
    /// terminal. An empty replay is ignored rather than taken as an empty
    /// conversation.
    ///
    /// The turn under way is kept: an agent stopped for being idle is started
    /// again by the next prompt, whose turn has begun before the agent
    /// replays. Truncating ends it, and what the agent says back to it would
    /// be dropped.
    fn rebuild_chat(&mut self, chat_uri: &str, turns: Vec<HistoryTurn>) {
        if turns.is_empty() {
            return;
        }
        if let Some(session_uri) = self.chat_sessions.get(chat_uri).cloned() {
            self.mark_written(&session_uri);
        }
        let under_way = self
            .chats
            .get(chat_uri)
            .and_then(|chat| chat.active_turn.clone());
        let loaded: Vec<Turn> = turns.into_iter().map(history_turn).collect();
        tracing::info!(
            chat_uri,
            turns = loaded.len(),
            "rebuilding the chat from the agent"
        );
        self.apply(
            chat_uri,
            StateAction::ChatTruncated(ChatTruncatedAction { turn_id: None }),
            None,
        );
        self.apply(
            chat_uri,
            StateAction::ChatTurnsLoaded(ChatTurnsLoadedAction {
                turns: loaded,
                turns_next_cursor: None,
            }),
            None,
        );
        if let Some(turn) = under_way {
            self.apply(
                chat_uri,
                StateAction::ChatTurnStarted(ChatTurnStartedAction {
                    turn_id: turn.id,
                    started_at: turn.started_at,
                    message: turn.message,
                    queued_message_id: None,
                    meta: None,
                }),
                None,
            );
        }
    }

    fn end_turn(
        &mut self,
        session_uri: &str,
        chat_uri: &str,
        turn_id: String,
        outcome: TurnOutcome,
    ) {
        let Some(started_at) = self
            .chats
            .get(chat_uri)
            .and_then(|chat| chat.active_turn.as_ref())
            .filter(|turn| turn.id == turn_id)
            .map(|turn| turn.started_at.clone())
        else {
            return;
        };
        if let Some(session) = self.sessions.get_mut(session_uri) {
            session.open_part = None;
            // Its tool calls end with it.
            session.tools.clear();
        }
        // So do the questions it left unanswered.
        self.drop_turn_requests(session_uri, &turn_id);
        let duration = millis_since(&started_at);
        let action = match outcome {
            TurnOutcome::Complete => StateAction::ChatTurnComplete(ChatTurnCompleteAction {
                turn_id,
                duration,
                meta: None,
            }),
            TurnOutcome::Cancelled => StateAction::ChatTurnCancelled(ChatTurnCancelledAction {
                turn_id,
                duration,
                meta: None,
            }),
            TurnOutcome::Failed(message) => StateAction::ChatError(ChatErrorAction {
                turn_id,
                duration,
                part: ErrorResponsePart {
                    error: error_info("agentError", message),
                    resumable: None,
                },
                meta: None,
            }),
        };
        self.apply(chat_uri, action, None);
    }

    /// Keeps the session's chat catalogue and the root catalogue in step with
    /// the chat's own state.
    fn sync_summaries(&mut self, session_uri: &str) {
        let Some(session) = self.sessions.get(session_uri) else {
            return;
        };
        let Some(chat) = self.chats.get(&session.chat) else {
            return;
        };
        let chat_uri = session.chat.clone();
        let (status, modified_at) = (shown_status(chat.status, session), chat.modified_at.clone());
        let title = session.state.title.clone();
        let catalogue_stale = session.state.chats.iter().any(|c| {
            c.resource == chat_uri && (c.status != status || c.modified_at != modified_at)
        });
        let announce = session.announced != (status, title.clone());

        if catalogue_stale {
            let updated = StateAction::SessionChatUpdated(SessionChatUpdatedAction {
                chat: chat_uri,
                changes: PartialChatSummary {
                    status: Some(status),
                    modified_at: Some(modified_at.clone()),
                    ..Default::default()
                },
            });
            self.apply(session_uri, updated, None);
        }
        if announce {
            if let Some(session) = self.sessions.get_mut(session_uri) {
                session.announced = (status, title.clone());
            }
            let changed = json!({
                "channel": ROOT_RESOURCE_URI,
                "session": session_uri,
                "changes": { "title": title, "status": status, "modifiedAt": modified_at },
            });
            self.broadcast(ROOT_RESOURCE_URI, "root/sessionSummaryChanged", &changed);
        }
    }
}

/// The session's folder, from what `createSession` asked for.
///
/// A folder is the reach the agent is given: everything under it is something
/// the agent can read, and a permission policy only covers what the agent
/// asks about, not what it reads on its own. So there is no default. A client
/// that wants the home folder says so, and the person sees which folder in
/// every dialog.
/// The dialog's name for a pending question: unique across sessions, so a
/// withdrawal takes down that question's panel and no other.
fn dialog_cookie(session_uri: &str, id: &str) -> String {
    format!("{session_uri}#{id}")
}

fn working_directory(dirs: Option<Vec<String>>) -> Result<PathBuf, RpcError> {
    let dirs = dirs.unwrap_or_default();
    let path = match dirs.as_slice() {
        [] => {
            return Err(RpcError::invalid_params(
                "a working directory is required: it is the reach the agent is given",
            ));
        }
        [dir] => uri::to_path(dir)
            .ok_or_else(|| RpcError::invalid_params(format!("not an absolute file URI: {dir}")))?,
        _ => {
            return Err(RpcError::invalid_params(
                "this host supports one working directory per session",
            ));
        }
    };
    if !path.is_dir() {
        return Err(RpcError::invalid_params(format!(
            "not a directory: {}",
            path.display()
        )));
    }
    Ok(path)
}

/// The answers synced on `request`, overlaid with the ones a completion
/// brings.
fn merged_answers(
    request: &ChatInputRequest,
    completed: Option<&HashMap<String, ChatInputAnswer>>,
) -> HashMap<String, ChatInputAnswer> {
    let mut answers = request.answers.clone().unwrap_or_default();
    answers.extend(
        completed
            .into_iter()
            .flatten()
            .map(|(k, v)| (k.clone(), v.clone())),
    );
    answers
}

/// The dialog that asks `request`, made by the agent called `agent` in `cwd`.
/// The dialog asks every select question itself, and leaves out a question of
/// a kind it cannot ask — free text, a number — when nothing turns on it:
/// Codex offers a note beside its choices, and a note nobody has to write is
/// no reason to send the whole question elsewhere. A *required* question of
/// such a kind is another matter, and then the dialog can only say what is
/// asked and offer to open Ask.
///
/// Every question is shown in full: its own words, and each option's label
/// with its description after a line break, which otto-islands draws under
/// the label.
pub fn question_prompt(
    agent: &str,
    provider: &str,
    icon: Option<&str>,
    request: &ChatInputRequest,
) -> Prompt {
    let questions: Vec<&ChatInputQuestion> = request.questions.iter().flatten().collect();
    // Only a message that says something of its own: "Please answer the
    // following questions" is the dialog's own job to convey, and repeating it
    // over the questions themselves is noise.
    let message = request.message.as_deref().filter(|m| says_something(m));
    // What each question asks. Claude's AskUserQuestion puts a lone question's
    // words in the request's message and leaves the field only its short
    // header; the message is the question then.
    let single = questions.len() == 1;
    let asks = |question: &ChatInputQuestion| -> Option<String> {
        let (title, text) = question_text(question)?;
        match message {
            Some(message) if single && title == Some(text) => Some(message.to_owned()),
            _ => Some(text.to_owned()),
        }
    };
    let texts: Vec<Option<String>> = questions.iter().map(|q| asks(q)).collect();
    // The message stands on its own unless a question already says it.
    let subtitle = message
        .filter(|message| !texts.iter().flatten().any(|text| text == message))
        .unwrap_or_default()
        .to_owned();

    // Every select question the dialog can ask itself; `None` as soon as one
    // it cannot ask is required, since answering around it would be a lie.
    let choices: Option<Vec<Choice>> = questions
        .iter()
        .zip(&texts)
        .filter_map(|(question, text)| {
            let (multi, options) = match question {
                ChatInputQuestion::SingleSelect(select) => (false, &select.options),
                ChatInputQuestion::MultiSelect(select) => (true, &select.options),
                question if elicitation::is_required(question) => return Some(None),
                // Optional, and not of a kind the dialog asks: left to Ask,
                // where the whole form is.
                _ => return None,
            };
            let Some(id) = elicitation::question_id(question) else {
                return Some(None);
            };
            if options.is_empty() {
                return Some(None);
            }
            let recommended: Vec<String> = options
                .iter()
                .filter(|option| option.recommended == Some(true))
                .map(|option| option.id.clone())
                .collect();
            Some(Some(Choice {
                id: id.to_owned(),
                label: text.clone().unwrap_or_default(),
                multi,
                options: options
                    .iter()
                    .map(|option| (option.id.clone(), option_label(option)))
                    .collect(),
                default: recommended
                    .first()
                    .cloned()
                    .unwrap_or_else(|| options[0].id.clone()),
                recommended,
            }))
        })
        .collect();
    // The questions the dialog asks itself are headed by who is asking, not
    // by a sentence about there being questions: the question is the heading.
    // A request it can only hand to Ask still says what happened — and counts
    // every question in it, not just the ones the dialog would have asked.
    let asked = choices
        .as_ref()
        .map_or(questions.len(), |choices| choices.len());
    let headline = if asked > 1 {
        format!("{agent} has some questions")
    } else {
        format!("{agent} has a question")
    };
    match choices.filter(|choices| !choices.is_empty()) {
        Some(choices) => Prompt {
            // Set when the prompt is escalated, which is what knows which
            // question in which session this is.
            cookie: String::new(),
            title: handle(provider, agent),
            handle_title: true,
            // One question a page says which page this is; a message that only
            // announces there are several questions would say it again.
            subtitle: if choices.len() > 1 {
                String::new()
            } else {
                subtitle
            },
            // No folder line: where the agent runs says nothing about the
            // question it asks. Permission prompts still carry it.
            body: String::new(),
            // The dialog owns the words for answering and skipping, and
            // localises them; only the button that opens Ask is ours, since
            // only this service knows there is an Ask to open.
            grant: String::new(),
            deny: String::new(),
            open: dialog::open_in_ask_label(),
            icon: icon.unwrap_or("dialog-question").into(),
            choices,
            quiet: false,
        },
        // A question the dialog cannot ask — free text, a number — makes the
        // whole request one to answer in Ask. The dialog says what is being
        // asked, as a readable list.
        None => Prompt {
            cookie: String::new(),
            title: headline,
            handle_title: false,
            body: questions
                .iter()
                .zip(&texts)
                .filter_map(|(question, text)| {
                    let mut block = text.clone()?;
                    for option in select_options(question) {
                        let label = match option.description.as_deref() {
                            Some(description) if !description.is_empty() => {
                                format!("{} \u{2014} {description}", option.label)
                            }
                            _ => option.label.clone(),
                        };
                        block.push_str("\n\u{2022} ");
                        block.push_str(&label);
                    }
                    Some(block)
                })
                .collect::<Vec<_>>()
                .join("\n\n"),
            subtitle,
            grant: String::new(),
            deny: String::new(),
            open: dialog::open_in_ask_label(),
            icon: icon.unwrap_or("dialog-question").into(),
            choices: Vec::new(),
            quiet: false,
        },
    }
}

/// An agent's handle, which is how a question is attributed to it: its
/// provider — the id it is configured under, whose own lowercasing stands —
/// or else a slug of its display name, or else just `@agent`.
fn handle(provider: &str, display_name: &str) -> String {
    let provider = provider.trim();
    if !provider.is_empty() {
        return format!("@{provider}");
    }
    let slug: String = display_name
        .trim()
        .trim_start_matches('@')
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_whitespace() { '-' } else { c })
        .collect();
    if slug.is_empty() {
        return "@agent".to_owned();
    }
    format!("@{slug}")
}

/// Whether an elicitation's message carries anything the questions under it
/// do not already say. "Please answer the following questions" is boilerplate:
/// the dialog says that by showing them. A message with a word of its own is
/// the agent's context, and is shown as it was written.
fn says_something(message: &str) -> bool {
    /// Words that only announce that there are questions. A message made of
    /// nothing but these says nothing.
    const FILLER: &[&str] = &[
        "a",
        "an",
        "answer",
        "answers",
        "below",
        "choose",
        "following",
        "from",
        "of",
        "one",
        "option",
        "options",
        "please",
        "question",
        "questions",
        "respond",
        "response",
        "select",
        "the",
        "these",
        "this",
        "to",
        "your",
    ];
    message
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .any(|word| !FILLER.contains(&word.to_lowercase().as_str()))
}

/// An option as the dialog labels it: its label, and its description after
/// a line break when it has one.
fn option_label(option: &ChatInputOption) -> String {
    match option.description.as_deref().map(str::trim) {
        Some(description) if !description.is_empty() => {
            format!("{}\n{description}", option.label)
        }
        _ => option.label.clone(),
    }
}

/// A question's title, if any, and the words it asks.
fn question_text(question: &ChatInputQuestion) -> Option<(Option<&str>, &str)> {
    let (title, message) = match question {
        ChatInputQuestion::Text(q) => (&q.title, &q.message),
        ChatInputQuestion::Number(q) | ChatInputQuestion::Integer(q) => (&q.title, &q.message),
        ChatInputQuestion::Boolean(q) => (&q.title, &q.message),
        ChatInputQuestion::SingleSelect(q) => (&q.title, &q.message),
        ChatInputQuestion::MultiSelect(q) => (&q.title, &q.message),
        ChatInputQuestion::Unknown(_) => return None,
    };
    Some((title.as_deref(), message))
}

/// The options of a select question; none for any other kind.
fn select_options(question: &ChatInputQuestion) -> &[ChatInputOption] {
    match question {
        ChatInputQuestion::SingleSelect(q) => &q.options,
        ChatInputQuestion::MultiSelect(q) => &q.options,
        _ => &[],
    }
}

/// A dialog's choices as submitted answers, by question id.
/// A dialog's picks as submitted answers, by question id: one option for a
/// single-select question, every picked option for a multi-select one — which
/// is answered even when nothing was picked, since picking none is an answer.
fn selected(
    request: &ChatInputRequest,
    selections: Vec<(String, String)>,
) -> HashMap<String, ChatInputAnswer> {
    let submitted = |value| ChatInputAnswer::Submitted(ChatInputAnswered { value });
    let mut answers = HashMap::new();
    for question in request.questions.iter().flatten() {
        let Some(id) = elicitation::question_id(question) else {
            continue;
        };
        let picked: Vec<String> = selections
            .iter()
            .filter(|(q, _)| q == id)
            .map(|(_, option)| option.clone())
            .collect();
        let value = match question {
            ChatInputQuestion::MultiSelect(_) => {
                ChatInputAnswerValue::SelectedMany(ChatInputSelectedManyAnswerValue {
                    value: picked,
                    freeform_values: None,
                })
            }
            _ => match picked.into_iter().next() {
                Some(option) => ChatInputAnswerValue::Selected(ChatInputSelectedAnswerValue {
                    value: option,
                    freeform_values: None,
                }),
                None => continue,
            },
        };
        answers.insert(id.to_owned(), submitted(value));
    }
    answers
}

/// The session's folder as a path: its first working directory, or home.
fn session_cwd(state: &SessionState) -> PathBuf {
    state
        .working_directories
        .iter()
        .flatten()
        .next()
        .and_then(|dir| uri::to_path(dir))
        .or_else(crate::xdg::home)
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// The root state's `_meta`: `otto.colours`, the frosted material each agent's
/// surfaces wear, by provider id, for the agents that have one. `AgentInfo`
/// has no such field, and the service owns the whole of `_meta`, so `None`
/// when no agent is coloured.
fn root_meta(backend: &dyn Backend, agents: &[AgentInfo]) -> Option<JsonObject> {
    let colours: serde_json::Map<String, Value> = agents
        .iter()
        .filter_map(|agent| {
            backend
                .colour(&agent.provider)
                .map(|colour| (agent.provider.clone(), Value::String(colour.to_owned())))
        })
        .collect();
    // Where each agent's sessions start when the client picks no folder.
    let folders: serde_json::Map<String, Value> = agents
        .iter()
        .filter_map(|agent| {
            let folder = backend.folder(&agent.provider)?;
            Some((
                agent.provider.clone(),
                Value::String(uri::from_path(folder)),
            ))
        })
        .collect();
    let mut otto = serde_json::Map::new();
    if !colours.is_empty() {
        otto.insert("colours".into(), Value::Object(colours));
    }
    if !folders.is_empty() {
        otto.insert("folders".into(), Value::Object(folders));
    }
    if otto.is_empty() {
        return None;
    }
    match json!({ "otto": Value::Object(otto) }) {
        Value::Object(object) => Some(object),
        _ => None,
    }
}

/// The session's `otto.terminal`: the command that opens the agent's own
/// session in a terminal and the folder to run it in, once the agent's id for
/// it is known and the backend has a way to open it. `None` otherwise.
fn terminal_meta(
    backend: &dyn Backend,
    state: &SessionState,
    agent_session: Option<&str>,
    written: bool,
) -> Option<Value> {
    let cwd = session_cwd(state);
    let agent_session = agent_session?;
    let enter = backend.enter(&state.provider, agent_session, &cwd, written)?;
    let command = backend.terminal(&state.provider, agent_session, &cwd, written);
    Some(json!({
        "command": command,
        // The same command with no terminal around it, for a client that is
        // already in one: `otto-agents new`.
        "enter": enter,
        "cwd": cwd.to_string_lossy(),
        "window": backend.window(&state.provider),
        // The agent's id for the session, which is how a client tells
        // that a terminal already has it open.
        "session": agent_session,
    }))
}

/// Whether the session's agent is running: started, and still taking
/// commands. One that ended on its own, such as a terminal closed outside
/// Otto, has let go of them.
fn agent_running(session: &Session) -> bool {
    session
        .commands
        .as_ref()
        .is_some_and(|commands| !commands.is_closed())
}

/// `meta` with `otto.<key>` set to `value`, or taken out for `None`. The
/// service owns the whole of a session's `_meta`, and every key under `otto`
/// is kept independently of the others; an empty `_meta` is `None`.
/// The keys of a session's `_meta.otto` a client may set: `marks`, what
/// Preview has drawn on the file, so the session shows them again.
const CLIENT_META: &[&str] = &["marks"];

fn with_otto_meta(meta: Option<JsonObject>, key: &str, value: Option<Value>) -> Option<JsonObject> {
    let mut meta = meta.unwrap_or_default();
    let otto = meta
        .entry("otto")
        .or_insert_with(|| Value::Object(JsonObject::new()));
    if let Value::Object(otto) = otto {
        match value {
            Some(value) => {
                otto.insert(key.to_owned(), value);
            }
            None => {
                otto.remove(key);
            }
        }
        if otto.is_empty() {
            meta.remove("otto");
        }
    }
    (!meta.is_empty()).then_some(meta)
}

/// The session's `otto.modes`, as [`HostState::set_modes`] writes it.
fn modes_meta(meta: Option<&JsonObject>) -> Option<&Value> {
    meta?.get("otto")?.get("modes")
}

pub(crate) fn new_session_state(provider: &str, folder_uri: &str) -> SessionState {
    SessionState {
        provider: provider.to_owned(),
        title: String::new(),
        status: SessionStatus::Idle.bits(),
        activity: None,
        origin: None,
        project: None,
        working_directories: Some(vec![folder_uri.to_owned()]),
        annotations: None,
        lifecycle: SessionLifecycle::Creating,
        creation_error: None,
        server_tools: None,
        active_clients: Vec::new(),
        chats: Vec::new(),
        default_chat: None,
        config: None,
        customizations: None,
        changesets: None,
        input_needed: None,
        meta: None,
    }
}

pub(crate) fn new_chat_state(uri: &str, now: &str) -> ChatState {
    ChatState {
        resource: uri.to_owned(),
        title: String::new(),
        status: SessionStatus::Idle.bits(),
        activity: None,
        modified_at: now.to_owned(),
        origin: Some(ChatOrigin::User),
        interactivity: None,
        working_directories: None,
        turns: Vec::new(),
        turns_next_cursor: None,
        active_turn: None,
        steering_message: None,
        queued_messages: None,
        draft: None,
        meta: None,
    }
}

fn error_info(error_type: &str, message: String) -> ErrorInfo {
    ErrorInfo {
        error_type: error_type.to_owned(),
        message,
        stack: None,
        meta: None,
    }
}

/// The chat app a message was written in away from the desktop, as the
/// `acp` facade marks it in the message's `_meta`: `otto.remote.via`.
fn remote_origin(message: &Message) -> Option<String> {
    let via = message
        .meta
        .as_ref()?
        .get("otto")?
        .get("remote")?
        .get("via")?;
    via.as_str()
        .map(str::trim)
        .filter(|via| !via.is_empty())
        .map(str::to_string)
}

/// What a message points the agent at. Only resources referenced by URI are
/// passed on; other kinds of attachment are not supported yet, and the text
/// still goes through without them.
fn attachments(message: &Message) -> Vec<Attachment> {
    message
        .attachments
        .iter()
        .flatten()
        .filter_map(|attachment| match attachment {
            MessageAttachment::Resource(resource) => Some(Attachment {
                name: resource.label.clone(),
                uri: resource.uri.clone(),
            }),
            other => {
                tracing::warn!(?other, "dropping an attachment this host cannot pass on");
                None
            }
        })
        .collect()
}

/// What a prompt shares with the agent, which may read it without asking:
/// its attachments, except from a chat app. A message marked as written there
/// shares nothing, so whoever can reach that chat cannot point the agent at a
/// file and have it read without the person at the desk being asked.
fn shared(message: &Message) -> Vec<Attachment> {
    if remote_origin(message).is_some() {
        return Vec::new();
    }
    attachments(message)
}

/// The current time as an RFC 3339 timestamp with millisecond precision.
pub fn now() -> String {
    format!("{:.3}", jiff::Timestamp::now())
}

fn millis_since(timestamp: &str) -> i64 {
    timestamp
        .parse::<jiff::Timestamp>()
        .map(|start| (jiff::Timestamp::now().as_millisecond() - start.as_millisecond()).max(0))
        .unwrap_or(0)
}

fn parse_params<T: DeserializeOwned>(params: Value) -> Result<T, RpcError> {
    serde_json::from_value(params).map_err(RpcError::invalid_params)
}

fn to_result<T: Serialize>(value: &T) -> Result<Value, RpcError> {
    serde_json::to_value(value).map_err(RpcError::internal)
}

/// A picture as a response part: the file it lives in, so a client reads the
/// bytes from disk rather than off the socket.
///
/// A `contentRef` has a URI, a size and a media type, and nowhere for a
/// caption, so what the agent called the picture is in the file's name; see
/// [`crate::images::ImageCache::store`].
fn image_part(image: &SharedImage) -> ResponsePart {
    let part = ResourceResponsePart {
        uri: crate::uri::from_path(&image.path),
        size_hint: i64::try_from(image.bytes).ok(),
        content_type: Some(image.media_type.clone()),
        nonce: None,
    };
    ResponsePart::ContentRef(part)
}

/// One replayed turn as the chat holds it. The agent replays what was said,
/// not how long it took, so there are no timings.
fn history_turn(turn: HistoryTurn) -> Turn {
    let response_parts = turn
        .parts
        .into_iter()
        .map(|part| match part {
            HistoryPart::Message(content) => ResponsePart::Markdown(MarkdownResponsePart {
                id: uuid::Uuid::new_v4().to_string(),
                content,
            }),
            HistoryPart::Thought(content) => ResponsePart::Reasoning(ReasoningResponsePart {
                id: uuid::Uuid::new_v4().to_string(),
                content,
            }),
            HistoryPart::Image(image) => image_part(&image),
            HistoryPart::ToolCall {
                tool_call_id,
                title,
                success,
            } => ResponsePart::ToolCall(Box::new(ToolCallResponsePart {
                // A replayed tool call is over; its title and whether it
                // worked is all the agent says about it.
                tool_call: ToolCallState::Completed(ToolCallCompletedState {
                    tool_call_id,
                    tool_name: String::new(),
                    display_name: title.clone(),
                    intention: None,
                    contributor: None,
                    meta: None,
                    invocation_message: StringOrMarkdown::Plain(title.clone()),
                    tool_input: None,
                    success,
                    past_tense_message: StringOrMarkdown::Plain(title),
                    content: None,
                    structured_content: None,
                    error: None,
                    confirmed: ToolCallConfirmationReason::NotNeeded,
                    selected_option: None,
                }),
            })),
        })
        .collect();
    Turn {
        id: uuid::Uuid::new_v4().to_string(),
        started_at: None,
        duration: None,
        message: Message {
            text: turn.prompt,
            origin: MessageOrigin {
                kind: MessageKind::User,
            },
            attachments: (!turn.attachments.is_empty()).then(|| {
                turn.attachments
                    .into_iter()
                    .map(|attachment| {
                        MessageAttachment::Resource(MessageResourceAttachment {
                            label: attachment.name,
                            uri: attachment.uri,
                            range: None,
                            display_kind: None,
                            meta: None,
                            size_hint: None,
                            content_type: None,
                            nonce: None,
                            selection: None,
                        })
                    })
                    .collect()
            }),
            model: None,
            agent: None,
            meta: None,
        },
        response_parts,
        usage: None,
        state: TurnState::Complete,
    }
}

/// The `_meta` a question's tool call carries: `otto.defaultOption`, the
/// option to start on, and `otto.optionKinds`, each option's ACP kind by id
/// (`allow_once`, `allow_always`, `reject_once`, `reject_always`).
fn question_meta(
    default_option_id: Option<String>,
    options: &[QuestionOption],
) -> Option<serde_json::Map<String, serde_json::Value>> {
    let mut otto = serde_json::Map::new();
    if let Some(id) = default_option_id {
        otto.insert("defaultOption".into(), id.into());
    }
    let kinds: serde_json::Map<String, serde_json::Value> = options
        .iter()
        .filter_map(|option| Some((option.id.clone(), serde_json::to_value(option.kind).ok()?)))
        .collect();
    if !kinds.is_empty() {
        otto.insert("optionKinds".into(), kinds.into());
    }
    (!otto.is_empty()).then(|| {
        let mut meta = serde_json::Map::new();
        meta.insert("otto".into(), otto.into());
        meta
    })
}

/// A session's status as clients see it: its chat's, what the agent does
/// outside the turns started here, and whether it was read.
fn shown_status(chat_status: u32, session: &Session) -> u32 {
    let read = if session.unread {
        0
    } else {
        SessionStatus::IsRead.bits()
    };
    chat_status | session.outside | read
}

#[cfg(test)]
mod tests {

    use super::*;

    fn queued(text: &str, attached: &[&str]) -> ChatPendingMessageSetAction {
        use ahp_types::state::{Message, MessageResourceAttachment};
        let attachments = attached
            .iter()
            .map(|uri| {
                MessageAttachment::Resource(MessageResourceAttachment {
                    label: "a.png".into(),
                    range: None,
                    display_kind: None,
                    meta: None,
                    uri: (*uri).into(),
                    size_hint: None,
                    content_type: None,
                    nonce: None,
                    selection: None,
                })
            })
            .collect::<Vec<_>>();
        ChatPendingMessageSetAction {
            kind: PendingMessageKind::Queued,
            id: "1".into(),
            message: Message {
                text: text.into(),
                origin: MessageOrigin {
                    kind: MessageKind::User,
                },
                attachments: (!attachments.is_empty()).then_some(attachments),
                model: None,
                agent: None,
                meta: None,
            },
        }
    }

    #[test]
    fn a_message_from_a_chat_app_shares_no_files() {
        let mut message = queued("read this", &["file:///home/me/.ssh/id_rsa"]).message;
        assert_eq!(shared(&message).len(), 1);
        let mut meta = JsonObject::new();
        meta.insert("otto".into(), json!({ "remote": { "via": "Telegram" } }));
        message.meta = Some(meta);
        assert!(shared(&message).is_empty());
    }

    #[test]
    fn a_request_can_be_its_attachments_alone() {
        assert!(HostState::check_queued(&queued("", &["file:///tmp/a.png"])).is_ok());
        assert!(HostState::check_queued(&queued("hi", &[])).is_ok());
        assert!(HostState::check_queued(&queued("  ", &[])).is_err());
    }
    use crate::agent::EchoBackend;

    fn connect() -> (Arc<Host>, Connection, mpsc::UnboundedReceiver<Outgoing>) {
        // The echo agent never asks for permission, so the dialog is never
        // shown.
        let host = Host::new(Arc::new(EchoBackend), Arc::new(dialog::Islands::default()));
        let (outbox, inbox) = mpsc::unbounded_channel();
        let conn = host.connect(outbox);
        (host, conn, inbox)
    }

    fn error_code(inbox: &mut mpsc::UnboundedReceiver<Outgoing>) -> Option<i64> {
        match inbox.try_recv() {
            Ok(Outgoing::Message(message)) => message["error"]["code"].as_i64(),
            _ => None,
        }
    }

    #[test]
    fn unsupported_version_closes_the_connection() {
        let (host, mut conn, mut inbox) = connect();
        let params = json!({ "channel": ROOT_RESOURCE_URI, "clientId": "c1", "protocolVersions": ["0.0.1"] });
        host.handle_request(&mut conn, json!(1), "initialize", params);
        assert_eq!(
            error_code(&mut inbox),
            Some(ahp_error_codes::UNSUPPORTED_PROTOCOL_VERSION.into())
        );
        assert!(conn.close_requested());
    }

    #[test]
    fn timestamps_have_millisecond_precision() {
        let timestamp = now();
        assert!(timestamp.parse::<jiff::Timestamp>().is_ok(), "{timestamp}");
        assert_eq!(
            timestamp.split('.').nth(1).map(str::len),
            Some(4),
            "{timestamp}"
        );
    }

    /// What claude-agent-acp sends for AskUserQuestion: a lone question's
    /// words in the message and only its header on the field; several
    /// questions' words on their fields, under a generic message. Options
    /// carry descriptions, and each question has its "Other" field.
    fn ask_user_question(questions: &[(&str, &str, bool)]) -> ChatInputRequest {
        let single = questions.len() == 1;
        let mut properties = serde_json::Map::new();
        for (index, (header, question, multi)) in questions.iter().enumerate() {
            let options = json!([
                { "const": "Keep it", "title": "Keep it",
                  "description": "Clients keep working; the table goes in the next release" },
                { "const": "Drop it", "title": "Drop it",
                  "description": "Older clients have to sign in again" },
                { "const": "Ask later", "title": "Ask later" },
            ]);
            let mut field = if *multi {
                json!({ "type": "array", "title": header, "items": { "anyOf": options } })
            } else {
                json!({ "type": "string", "title": header, "oneOf": options })
            };
            if !single {
                field["description"] = json!(question);
            }
            properties.insert(format!("question_{index}"), field);
            properties.insert(
                format!("question_{index}_custom"),
                json!({
                    "type": "string",
                    "title": "Other",
                    "description": "Type your own answer (optional).",
                    "_meta": { "_askUserQuestionCustomAnswer": {
                        "questionId": format!("question_{index}"), "isCustomAnswer": true } },
                }),
            );
        }
        let message = if single {
            questions[0].1
        } else {
            "Please answer the following questions."
        };
        let schema = json!({ "type": "object", "properties": properties });
        crate::elicitation::form("r1", message, &schema).request
    }

    const LONG: &str = "Should the migration keep the legacy session table until every \
        client has upgraded, or drop it in this release and accept that clients older \
        than three months will have to sign in again?";

    /// A question from the desktop's own helper wears Otto's face, as its
    /// permission dialogs do; every other agent keeps the question glyph.
    #[test]
    fn a_question_from_otto_wears_ottos_face() {
        let request = ask_user_question(&[("Migration", LONG, false)]);
        assert_eq!(
            question_prompt("Otto", "otto", Some("otto-files"), &request).icon,
            "otto-files"
        );
        assert_eq!(
            question_prompt("Claude", "claude", None, &request).icon,
            "dialog-question"
        );
    }

    #[test]
    fn a_lone_question_is_asked_in_its_own_words() {
        let request = ask_user_question(&[("Migration", LONG, false)]);
        let prompt = question_prompt("Claude", "claude", None, &request);
        assert_eq!(prompt.title, "@claude");
        assert!(prompt.handle_title);
        // The question is the group's label, not a header, and not repeated.
        assert_eq!(prompt.subtitle, "");
        let [choice] = &prompt.choices[..] else {
            panic!("one choice group: {:?}", prompt.choices);
        };
        assert_eq!(choice.label, LONG);
        assert_eq!(
            choice.options,
            [
                (
                    "Keep it".to_owned(),
                    "Keep it\nClients keep working; the table goes in the next release".to_owned()
                ),
                (
                    "Drop it".to_owned(),
                    "Drop it\nOlder clients have to sign in again".to_owned()
                ),
                ("Ask later".to_owned(), "Ask later".to_owned()),
            ]
        );
        assert_eq!((prompt.grant.as_str(), prompt.deny.as_str()), ("", ""));
    }

    #[test]
    fn every_question_is_asked_when_there_are_several() {
        let request = ask_user_question(&[
            ("Migration", LONG, false),
            ("Rollout", "Which environments should get it first?", false),
        ]);
        let prompt = question_prompt("Claude", "claude", None, &request);
        // Who is asking, small at the top; the questions are the headings.
        assert_eq!(prompt.title, "@claude");
        assert!(prompt.handle_title);
        // The pages say "1 of 2"; the message that only announces there are
        // several questions would say it again.
        assert_eq!(prompt.subtitle, "");
        let labels: Vec<&str> = prompt.choices.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(labels, [LONG, "Which environments should get it first?"]);
        assert!(prompt.choices.iter().all(|c| c.options.len() == 3));
    }

    #[test]
    fn multi_select_questions_are_asked_as_their_own_groups() {
        let request = ask_user_question(&[
            ("Migration", LONG, false),
            ("Rollout", "Which environments?", true),
        ]);
        let prompt = question_prompt("Claude", "claude", None, &request);
        let multi: Vec<bool> = prompt.choices.iter().map(|c| c.multi).collect();
        assert_eq!(multi, [false, true]);
        // The words for answering are the dialog's own; only the question and
        // the button that opens Ask come from here.
        assert_eq!((prompt.grant.as_str(), prompt.deny.as_str()), ("", ""));
        assert_eq!(prompt.open, "Open in Ask");
        assert_eq!(prompt.choices[1].label, "Which environments?");
        assert_eq!(prompt.choices[1].options.len(), 3);
    }

    /// A request whose select questions come with a free-text field, the way
    /// Codex asks: the choices are the question, and the note is left to Ask.
    #[test]
    fn an_optional_question_of_another_kind_is_left_out_of_the_dialog() {
        let request = with_text_question(
            ask_user_question(&[("Migration", LONG, false)]),
            "Anything to add?",
            None,
        );
        let prompt = question_prompt("Claude", "claude", None, &request);
        let labels: Vec<&str> = prompt.choices.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(labels, ["Migration"]);
        // Asked here, so headed by who is asking rather than by a headline.
        assert!(prompt.handle_title);
        // The note is not spelled out: the dialog asks what it can ask, and
        // Ask has the whole form for anyone who wants the rest of it.
        assert_eq!(prompt.body, "");
    }

    /// `request` with a free-text question after its own.
    fn with_text_question(
        mut request: ChatInputRequest,
        message: &str,
        required: Option<bool>,
    ) -> ChatInputRequest {
        let mut questions = request.questions.take().unwrap();
        questions.push(ChatInputQuestion::Text(
            ahp_types::state::ChatInputTextQuestion {
                id: "name".into(),
                title: None,
                message: message.into(),
                required,
                format: None,
                min: None,
                max: None,
                default_value: None,
            },
        ));
        request.questions = Some(questions);
        request
    }

    #[test]
    fn a_required_question_of_another_kind_is_spelled_out_with_every_option() {
        let request = with_text_question(
            ask_user_question(&[("Migration", LONG, false)]),
            "What should it be called?",
            Some(true),
        );
        let prompt = question_prompt("Claude", "claude", None, &request);
        assert!(prompt.choices.is_empty());
        // Nothing to ask here: the dialog says what happened instead.
        assert_eq!(prompt.title, "Claude has some questions");
        assert!(!prompt.handle_title);
        assert_eq!(prompt.grant, "");
        assert_eq!(prompt.open, "Open in Ask");
        let options = "\n\u{2022} Keep it \u{2014} Clients keep working; the table goes in the next release\
            \n\u{2022} Drop it \u{2014} Older clients have to sign in again\
            \n\u{2022} Ask later";
        // Two questions now, so the field's own words are its header — the
        // message's words belong to a question asked on its own.
        assert_eq!(
            prompt.body,
            format!("Migration{options}\n\nWhat should it be called?")
        );
    }

    #[test]
    fn a_lone_multi_select_question_is_asked_in_the_messages_words() {
        let request = ask_user_question(&[("Rollout", "Which environments?", true)]);
        let prompt = question_prompt("Claude", "claude", None, &request);
        let [choice] = &prompt.choices[..] else {
            panic!("one choice group: {:?}", prompt.choices);
        };
        assert!(choice.multi);
        assert_eq!(choice.label, "Which environments?");
        // A lone question keeps its message as its words, so nothing repeats.
        assert_eq!(prompt.subtitle, "");
    }

    #[test]
    fn picks_come_back_as_one_answer_per_question() {
        let request = ask_user_question(&[
            ("Migration", LONG, false),
            ("Rollout", "Which environments?", true),
        ]);
        let picks = vec![
            ("question_0".to_owned(), "Drop it".to_owned()),
            ("question_1".to_owned(), "Keep it".to_owned()),
            ("question_1".to_owned(), "Ask later".to_owned()),
        ];
        let answers = selected(&request, picks);
        let value = |id: &str| match answers.get(id) {
            Some(ChatInputAnswer::Submitted(answered)) => answered.value.clone(),
            other => panic!("no answer for {id}: {other:?}"),
        };
        assert!(matches!(
            value("question_0"),
            ChatInputAnswerValue::Selected(selected) if selected.value == "Drop it"
        ));
        assert!(matches!(
            value("question_1"),
            ChatInputAnswerValue::SelectedMany(many) if many.value == ["Keep it", "Ask later"]
        ));

        // Picking nothing in a multi-select question is still an answer; a
        // single-select question with no pick is simply unanswered.
        let answers = selected(&request, Vec::new());
        assert!(!answers.contains_key("question_0"));
        assert!(matches!(
            value_of(&answers, "question_1"),
            Some(ChatInputAnswerValue::SelectedMany(many)) if many.value.is_empty()
        ));
    }

    fn value_of(
        answers: &HashMap<String, ChatInputAnswer>,
        id: &str,
    ) -> Option<ChatInputAnswerValue> {
        match answers.get(id) {
            Some(ChatInputAnswer::Submitted(answered)) => Some(answered.value.clone()),
            _ => None,
        }
    }

    /// Writes the dialog for the request at `$OTTO_QUESTIONS_JSON` (default
    /// `/tmp/claude-1000/three_questions.json`) to `$OTTO_PROMPT_DUMP`
    /// (default `/tmp/claude-1000/shots/prompt.txt`), for otto-islands'
    /// `render_prompt_dump` to draw. A tab-separated line per field.
    #[test]
    #[ignore = "writes a file for the offscreen dialog render"]
    fn dump_prompt_for_render() {
        let input = std::env::var("OTTO_QUESTIONS_JSON")
            .unwrap_or_else(|_| "/tmp/claude-1000/three_questions.json".into());
        let output = std::env::var("OTTO_PROMPT_DUMP")
            .unwrap_or_else(|_| "/tmp/claude-1000/shots/prompt.txt".into());
        let request: ChatInputRequest =
            serde_json::from_str(&std::fs::read_to_string(input).unwrap()).unwrap();
        let prompt = question_prompt("Claude", "claude", None, &request);
        let esc = |s: &str| {
            s.replace('\\', "\\\\")
                .replace('\n', "\\n")
                .replace('\t', " ")
        };
        let mut out = String::new();
        for (key, value) in [
            ("title", &prompt.title),
            ("subtitle", &prompt.subtitle),
            ("body", &prompt.body),
            ("icon", &prompt.icon),
            ("grant", &prompt.grant),
            ("deny", &prompt.deny),
            ("open", &prompt.open),
        ] {
            out.push_str(&format!("{key}\t{}\n", esc(value)));
        }
        out.push_str(&format!("handle\t{}\n", u8::from(prompt.handle_title)));
        for (key, value) in crate::dialog::question_labels(&prompt) {
            out.push_str(&format!("label\t{key}\t{}\n", esc(&value)));
        }
        for choice in &prompt.choices {
            out.push_str(&format!(
                "group\t{}\t{}\t{}\n",
                esc(&choice.id),
                u8::from(choice.multi),
                esc(&choice.label)
            ));
            for (id, label) in &choice.options {
                out.push_str(&format!("option\t{}\t{}\n", esc(id), esc(label)));
            }
        }
        std::fs::write(output, out).unwrap();
    }
}
