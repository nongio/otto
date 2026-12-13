//! The agent sessions otto-agents has, as rows, and a feed that keeps them.
//!
//! Agents mode lists the sessions under its field, and the side canvas lists
//! them in a panel of its own. Both build their rows here, so a session reads
//! the same in either place: its title, then whose it is, what it is doing and
//! where it works.
//!
//! [`SessionFeed`] is the list without a conversation: it connects, lists the
//! agents and the sessions, and lists the sessions again whenever the service
//! announces a change to them, until it is dropped. The launcher's own
//! connection, which also follows a session, lives in its Ask mode.

// Rust guideline compliant 2026-02-21

use std::os::fd::RawFd;
use std::path::Path;
use std::time::Duration;

use ahp::{Client, ClientConfig, SubscriptionEvent};
use ahp_types::commands::ListSessionsResult;
use ahp_types::state::{AgentInfo, SessionStatus, SessionSummary, SnapshotState};
use ahp_types::{PROTOCOL_VERSION, ROOT_RESOURCE_URI};
use otto_agents_client::default_url;
use otto_agents_client::uri::to_path as path_from_uri;
use serde_json::json;
use serde_json::Value;
use tokio::sync::{mpsc, oneshot};

use crate::item::{Activity, Item, Origin};
use crate::link::{reach, Link, Reporter};
use crate::opener::Opener;

/// How long connecting may take before the service counts as not running.
///
/// Connecting is one round trip to a local service. Past this, the service is
/// not answering, and saying so beats a list that looks like it is loading.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);

/// Any error from the connection, sendable between threads.
pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// Connect to the service at `url` and introduce the client as `name`.
///
/// # Errors
///
/// Fails when the socket cannot be reached or the handshake does not finish.
pub async fn connect(url: &str, name: &str) -> Result<Client, BoxError> {
    let transport = otto_agents_client::connect(url).await?;
    let client = Client::connect(transport, ClientConfig::default()).await?;
    client
        .initialize(name.into(), vec![PROTOCOL_VERSION.into()], Vec::new())
        .await?;
    Ok(client)
}

/// The sessions the service has, most recently changed first.
///
/// # Errors
///
/// Fails when the request does not get an answer the protocol can read.
pub async fn list_sessions(client: &Client) -> Result<Vec<SessionSummary>, BoxError> {
    let listed: ListSessionsResult = client
        .request("listSessions", json!({ "channel": ROOT_RESOURCE_URI }))
        .await?;
    Ok(listed.items)
}

/// The sessions whose titles, or the word in their pill, contain `query`, as
/// rows from `source`, grouped by what they are doing, as herdr reports it,
/// each group under a header row ([`Item::heading`]): Needs input, Working,
/// Done (finished and not yet looked at), then Idle, which ends with the ones
/// nothing runs. A group with no rows has no header. Within a group they
/// keep the service's order, the latest first.
///
/// Each session row's [`Origin::index`] is the session's place in
/// `sessions`, so a row picked from a narrowed list still names the right
/// session; a header's is [`Origin::HEADING`], which names none. `agents` names
/// the agent behind each session; one it does not know is named by its id.
pub fn session_items(
    sessions: &[SessionSummary],
    agents: &[AgentInfo],
    source: usize,
    query: &str,
) -> Vec<Item> {
    let query = query.trim().to_lowercase();
    let home = otto_kit::xdg::home();
    let agent_name = |provider: &str| {
        agents
            .iter()
            .find(|agent| agent.provider == provider)
            .map(|agent| agent.display_name.as_str())
    };
    let mut rows = sessions
        .iter()
        .enumerate()
        .filter(|(_, session)| {
            query.is_empty()
                || session.title.to_lowercase().contains(&query)
                || session_pill(session).is_some_and(|pill| pill.to_lowercase().contains(&query))
        })
        .map(|(index, session)| Item {
            title: if session.title.is_empty() {
                otto_kit::t_owned!("launcher-agents-untitled")
            } else {
                session.title.clone()
            },
            subtitle: Some(session_subtitle(
                session,
                agent_name(&session.provider),
                home.as_deref(),
            )),
            icon: None,
            activity: Some(session_activity(session)),
            checked: None,
            search_terms: Vec::new(),
            pill: session_pill(session),
            heading: false,
            origin: Origin { source, index },
        })
        .collect::<Vec<_>>();
    rows.sort_by_key(|row| activity_rank(row.activity));
    let mut grouped = Vec::with_capacity(rows.len() + Group::ALL.len());
    let mut current = None;
    for row in rows {
        let group = Group::of(row.activity);
        if current != Some(group) {
            grouped.push(Item::heading(group.title(), source));
            current = Some(group);
        }
        grouped.push(row);
    }
    grouped
}

/// A group in the session list, herdr's states, in the order they are
/// listed: the sessions that need the person first, then the ones at work,
/// the finished ones nobody has looked at, and the idle ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    NeedsInput,
    Working,
    Done,
    Idle,
}

impl Group {
    const ALL: [Self; 4] = [Self::NeedsInput, Self::Working, Self::Done, Self::Idle];

    /// The group of a session doing `activity`. The ones nothing runs are
    /// idle too.
    fn of(activity: Option<Activity>) -> Self {
        match activity {
            Some(Activity::Waiting) => Self::NeedsInput,
            Some(Activity::Working) => Self::Working,
            Some(Activity::Done) => Self::Done,
            Some(Activity::Idle | Activity::Dormant) | None => Self::Idle,
        }
    }

    /// The group's header.
    fn title(self) -> String {
        match self {
            Self::NeedsInput => otto_kit::t_owned!("agents-group-needs-input"),
            Self::Working => otto_kit::t_owned!("agents-group-working"),
            Self::Done => otto_kit::t_owned!("agents-group-done"),
            Self::Idle => otto_kit::t_owned!("agents-group-idle"),
        }
    }
}

/// Where a row goes in the session list: its group, and within Idle the
/// ones nothing runs after the rest.
fn activity_rank(activity: Option<Activity>) -> u8 {
    match activity {
        Some(Activity::Waiting) => 0,
        Some(Activity::Working) => 1,
        Some(Activity::Done) => 2,
        Some(Activity::Idle) | None => 3,
        Some(Activity::Dormant) => 4,
    }
}

/// The word in a session's pill, which tells where it is had: "Studio" for
/// one Preview started about a file, which opens there again; otherwise the
/// chat app it was last written to from, as [`session_remote`] says. A local
/// session wears none.
pub fn session_pill(session: &SessionSummary) -> Option<String> {
    match Opener::from_meta(session.meta.as_ref()) {
        Opener::Preview { .. } => Some(STUDIO.to_owned()),
        Opener::Ask => session_remote(session),
    }
}

/// The pill of a session Preview started: the name of its agent.
const STUDIO: &str = "Studio";

/// The chat app the session was last written to from, away from the desktop,
/// as the service keeps it in the session's `_meta` under `otto.remote`.
pub fn session_remote(session: &SessionSummary) -> Option<String> {
    let via = session
        .meta
        .as_ref()?
        .get("otto")?
        .get("remote")?
        .as_str()?;
    (!via.trim().is_empty()).then(|| via.to_owned())
}

/// What a session is doing, as the dot in its row shows it.
pub fn session_activity(session: &SessionSummary) -> Activity {
    let status = SessionStatus::from_bits(session.status);
    if status.contains(SessionStatus::InputNeeded) {
        Activity::Waiting
    } else if status.contains(SessionStatus::InProgress) {
        Activity::Working
    } else if session
        .meta
        .as_ref()
        .and_then(|meta| meta.get("otto")?.get("running")?.as_bool())
        == Some(false)
    {
        // Kept, but nothing runs it: a session the service would start again.
        Activity::Dormant
    } else if !status.contains(SessionStatus::IsRead) {
        Activity::Done
    } else {
        Activity::Idle
    }
}

/// A session row's second line: `@agent · status · folder`.
pub fn session_subtitle(
    session: &SessionSummary,
    agent: Option<&str>,
    home: Option<&Path>,
) -> String {
    let status = SessionStatus::from_bits(session.status);
    let status = if status.contains(SessionStatus::InputNeeded) {
        otto_kit::t_owned!("launcher-agents-needs-input")
    } else if status.contains(SessionStatus::InProgress) {
        otto_kit::t_owned!("launcher-agents-working")
    } else if status.contains(SessionStatus::Error) {
        otto_kit::t_owned!("launcher-agents-error")
    } else if !status.contains(SessionStatus::IsRead) {
        otto_kit::t_owned!("launcher-agents-done")
    } else {
        otto_kit::t_owned!("launcher-agents-idle")
    };
    let folder = session
        .working_directories
        .iter()
        .flatten()
        .next()
        .and_then(|uri| path_from_uri(uri));
    // The agent leads, as a handle: whose session this is comes before what it
    // is doing. Unknown providers still name themselves, since the id is what
    // the configuration calls them.
    let agent = agent.unwrap_or(session.provider.as_str());
    let head = if agent.is_empty() {
        status
    } else {
        format!("@{agent} · {status}")
    };
    match folder {
        Some(folder) => format!("{head} · {}", otto_kit::xdg::tilde_in(&folder, home)),
        None => head,
    }
}

/// Where a [`SessionFeed`] stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedStatus {
    /// Connecting, or listing for the first time.
    Connecting,
    /// The sessions are listed, and kept up to date.
    Listed,
    /// The service is not running, or stopped answering.
    Unreachable,
}

/// What the feed's thread reports.
enum Update {
    Agents(Vec<AgentInfo>),
    Sessions(Vec<SessionSummary>),
    Unreachable(String),
}

/// The service's sessions, listed and kept up to date in the background.
///
/// The connection lives on a thread of its own — a [`Link`] — with an async
/// runtime the caller's loop does not need to have, and reports back over a
/// channel, waking the loop through [`Self::poll_fd`]. Dropping the feed closes the
/// connection: a feed is for as long as the list is on screen.
///
/// # Examples
///
/// ```no_run
/// use otto_agents_kit::sessions::{FeedStatus, SessionFeed};
///
/// let mut feed = SessionFeed::start("otto-canvas");
/// // In the caller's loop, once `feed.poll_fd()` is readable:
/// if feed.pump() && feed.status() == FeedStatus::Listed {
///     for row in feed.items(0, "") {
///         println!("{}", row.title);
///     }
/// }
/// ```
pub struct SessionFeed {
    link: Link<Update>,
    agents: Vec<AgentInfo>,
    sessions: Vec<SessionSummary>,
    status: FeedStatus,
    /// The sessions to remove, by URI, for the thread to ask the service.
    deletes: mpsc::UnboundedSender<String>,
    /// Dropped with the feed, which is what tells the thread to hang up.
    _stop: oneshot::Sender<()>,
}

impl SessionFeed {
    /// Connect to the service `OTTO_AGENTS_URL` names, or the default one,
    /// introducing the client as `name`.
    pub fn start(name: &str) -> Self {
        let url = std::env::var("OTTO_AGENTS_URL").unwrap_or_else(|_| default_url());
        Self::connect(url, name)
    }

    /// Connect to the service at `url`, introducing the client as `name`.
    ///
    /// # Panics
    ///
    /// Panics when the process cannot make a socket pair or start a thread,
    /// which only happens when it is out of descriptors or memory.
    pub fn connect(url: String, name: &str) -> Self {
        let (stop, stopped) = oneshot::channel();
        let (deletes, deleted) = mpsc::unbounded_channel();
        let name = name.to_owned();
        let link = Link::start("session-feed", Update::Unreachable, |reporter| async move {
            feed(&url, &name, stopped, deleted, &reporter).await;
        });

        Self {
            link,
            agents: Vec::new(),
            sessions: Vec::new(),
            status: FeedStatus::Connecting,
            deletes,
            _stop: stop,
        }
    }

    /// The socket that becomes readable when there is news.
    pub fn poll_fd(&self) -> RawFd {
        self.link.poll_fd()
    }

    /// Take in whatever the thread has reported. Never blocks. Returns
    /// whether anything changed.
    pub fn pump(&mut self) -> bool {
        let mut changed = false;
        for update in self.link.drain() {
            changed = true;
            match update {
                Update::Agents(agents) => self.agents = agents,
                Update::Sessions(sessions) => {
                    self.sessions = sessions;
                    self.status = FeedStatus::Listed;
                }
                Update::Unreachable(error) => {
                    tracing::info!(%error, "the agent service is unreachable");
                    self.status = FeedStatus::Unreachable;
                }
            }
        }
        changed
    }

    /// Where the feed stands.
    pub fn status(&self) -> FeedStatus {
        self.status
    }

    /// The sessions, most recently changed first.
    pub fn sessions(&self) -> &[SessionSummary] {
        &self.sessions
    }

    /// Remove the session at `index` in [`SessionFeed::sessions`] for good.
    ///
    /// It leaves the list at once; the service's list replaces it once the
    /// service has removed it. Returns whether there was such a session.
    pub fn delete(&mut self, index: usize) -> bool {
        if index >= self.sessions.len() {
            return false;
        }
        let session = self.sessions.remove(index);
        // A closed channel means the thread has gone, and with it the
        // connection: there is nobody to ask.
        let _ = self.deletes.send(session.resource);
        true
    }

    /// The sessions whose titles contain `query` as rows from `source`, as
    /// agents mode lists them. Each row's [`Origin::index`] is the session's
    /// place in [`SessionFeed::sessions`].
    pub fn items(&self, source: usize, query: &str) -> Vec<Item> {
        session_items(&self.sessions, &self.agents, source, query)
    }
}

/// The feed's thread: connect, list, and list again on every change the
/// service announces, until the feed is dropped.
async fn feed(
    url: &str,
    name: &str,
    mut stopped: oneshot::Receiver<()>,
    mut deletes: mpsc::UnboundedReceiver<String>,
    reporter: &Reporter<Update>,
) {
    let client = match reach(url, name).await {
        Ok(client) => client,
        Err(err) => {
            reporter.send(Update::Unreachable(err));
            return;
        }
    };

    // The root channel carries the catalogue's news: sessions added, removed
    // and changed. Without it the list would be as old as the connection.
    let mut root = match client.subscribe(ROOT_RESOURCE_URI.to_string()).await {
        Ok((subscribed, root)) => {
            if let Some(SnapshotState::Root(state)) = subscribed.snapshot.map(|s| s.state) {
                reporter.send(Update::Agents(state.agents));
            }
            Some(root)
        }
        Err(err) => {
            tracing::warn!(%err, "could not subscribe to the agent service's catalogue");
            None
        }
    };
    relist(&client, reporter).await;

    loop {
        let event = async {
            match root.as_mut() {
                Some(root) => root.recv().await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            _ = &mut stopped => break,
            Some(session) = deletes.recv() => {
                let disposed: Result<Value, _> = client
                    .request("disposeSession", json!({ "channel": session }))
                    .await;
                if let Err(err) = disposed {
                    tracing::warn!(%err, %session, "could not remove the session");
                }
                // The catalogue announces the removal too, but a feed without
                // it would otherwise keep showing a session it no longer has,
                // or hide one the service would not remove.
                relist(&client, reporter).await;
            }
            event = event => match event {
                Some(
                    SubscriptionEvent::SessionAdded(_)
                    | SubscriptionEvent::SessionRemoved(_)
                    | SubscriptionEvent::SessionSummaryChanged(_),
                ) => relist(&client, reporter).await,
                Some(_) => {}
                None => {
                    reporter.send(Update::Unreachable(
                        "otto-agents closed the connection".into(),
                    ));
                    break;
                }
            },
        }
    }
    client.shutdown().await;
}

async fn relist(client: &Client, reporter: &Reporter<Update>) {
    match list_sessions(client).await {
        Ok(sessions) => reporter.send(Update::Sessions(sessions)),
        Err(err) => tracing::warn!(%err, "could not list the sessions"),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    /// The session rows of `rows`, without the group headers.
    fn sessions_only(rows: Vec<Item>) -> Vec<Item> {
        rows.into_iter().filter(|row| !row.heading).collect()
    }

    fn summary(id: &str, title: &str, provider: &str) -> SessionSummary {
        serde_json::from_value(json!({
            "resource": format!("ahp-session:/{id}"),
            "provider": provider,
            "title": title,
            // Idle, and read.
            "status": 33,
            "createdAt": "2026-01-01T00:00:00Z",
            "modifiedAt": "2026-01-01T00:00:00Z",
        }))
        .expect("a session summary")
    }

    fn pump_until(feed: &mut SessionFeed, done: impl Fn(&SessionFeed) -> bool) -> bool {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            feed.pump();
            if done(feed) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    #[test]
    fn studio_and_telegram_sessions_wear_their_own_pills() {
        let mut studio = summary("a", "Brighter sky", "claude");
        studio.meta = json!({ "otto": {
            "app": "otto-preview",
            "subject": ["file:///home/me/sky.jpg"],
            "remote": "Telegram",
        } })
        .as_object()
        .cloned();
        let mut phone = summary("b", "Groceries", "claude");
        phone.meta = json!({ "otto": { "remote": "Telegram" } })
            .as_object()
            .cloned();
        let local = summary("c", "Fix the build", "claude");
        let sessions = [studio, phone, local];

        let rows = sessions_only(session_items(&sessions, &[], 0, ""));
        let pills: Vec<_> = rows.iter().map(|row| row.pill.as_deref()).collect();
        assert_eq!(pills, [Some("Studio"), Some("Telegram"), None]);
        let rows = sessions_only(session_items(&sessions, &[], 0, "studio"));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].title, "Brighter sky");
    }

    #[test]
    fn rows_are_grouped_by_what_their_session_is_doing() {
        let with_status = |id: &str, status: u32| {
            let mut session = summary(id, id, "claude");
            session.status = status;
            session
        };
        let mut dormant = with_status("dormant", SessionStatus::IsRead.bits());
        dormant.meta = json!({ "otto": { "running": false } }).as_object().cloned();
        let sessions = [
            with_status("idle", (SessionStatus::Idle | SessionStatus::IsRead).bits()),
            dormant,
            with_status("working", SessionStatus::InProgress.bits()),
            with_status("done", SessionStatus::Idle.bits()),
            with_status("waiting", SessionStatus::InputNeeded.bits()),
            with_status("working too", SessionStatus::InProgress.bits()),
        ];
        let rows = session_items(&sessions, &[], 0, "");
        let titles: Vec<_> = rows
            .iter()
            .map(|row| match row.heading {
                true => format!("# {}", row.title),
                false => row.title.clone(),
            })
            .collect();
        assert_eq!(
            titles,
            [
                "# Needs input",
                "waiting",
                "# Working",
                "working",
                "working too",
                "# Done",
                "done",
                "# Idle",
                "idle",
                "dormant"
            ]
        );
        // Each session row still names its session's place in the service's
        // list; a header names none.
        assert_eq!(rows[0].origin.index, Origin::HEADING);
        assert_eq!(rows[1].origin.index, 4);
        assert_eq!(rows[6].origin.index, 3);
    }

    #[test]
    fn a_group_with_no_rows_has_no_header() {
        let with_status = |id: &str, status: u32| {
            let mut session = summary(id, id, "claude");
            session.status = status;
            session
        };
        let sessions = [
            with_status("fix the build", SessionStatus::InProgress.bits()),
            with_status("idle", (SessionStatus::Idle | SessionStatus::IsRead).bits()),
            with_status(
                "build docs",
                (SessionStatus::Idle | SessionStatus::IsRead).bits(),
            ),
        ];
        let headers = |rows: &[Item]| -> Vec<String> {
            rows.iter()
                .filter(|row| row.heading)
                .map(|row| row.title.clone())
                .collect()
        };
        let rows = session_items(&sessions, &[], 0, "");
        assert_eq!(headers(&rows), ["Working", "Idle"]);
        // Narrowed, only the groups with a match keep their header.
        let rows = session_items(&sessions, &[], 0, "fix");
        assert_eq!(headers(&rows), ["Working"]);
        assert_eq!(rows.len(), 2);
        assert!(session_items(&sessions, &[], 0, "nothing").is_empty());
    }

    #[test]
    fn rows_keep_their_place_in_the_list_when_narrowed() {
        let sessions = [
            summary("a", "Fix the build", "claude"),
            summary("b", "", "claude"),
            summary("c", "Tidy the docs", "codex"),
        ];
        let rows = sessions_only(session_items(&sessions, &[], 3, "docs"));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].title, "Tidy the docs");
        assert_eq!(
            rows[0].origin,
            Origin {
                source: 3,
                index: 2
            }
        );

        let rows = sessions_only(session_items(&sessions, &[], 0, ""));
        assert_eq!(rows.len(), 3);
        assert_eq!(
            rows[1].title,
            otto_kit::t_owned!("launcher-agents-untitled")
        );
        // An agent nobody named is named by its id.
        assert!(rows[2]
            .subtitle
            .as_deref()
            .is_some_and(|line| line.starts_with("@codex · ")));
    }

    #[test]
    fn a_feed_without_a_service_says_so() {
        // Nothing listens on the discard port.
        let mut feed = SessionFeed::connect("ws://127.0.0.1:9".into(), "test");
        assert_eq!(feed.status(), FeedStatus::Connecting);
        assert!(pump_until(&mut feed, |feed| feed.status() == FeedStatus::Unreachable));
        assert!(feed.sessions().is_empty());
    }

    #[test]
    fn a_deleted_session_leaves_the_list_at_once() {
        let mut feed = SessionFeed::connect("ws://127.0.0.1:9".into(), "test");
        feed.sessions = vec![summary("a", "First", "pi"), summary("b", "Second", "pi")];
        assert!(!feed.delete(2));
        assert!(feed.delete(0));
        let titles: Vec<_> = sessions_only(feed.items(0, ""))
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert_eq!(titles, ["Second"]);
    }

    /// Against a live service: `otto-agents serve --echo`, with
    /// `OTTO_AGENTS_URL` pointing at it when it is not on the default socket.
    #[test]
    #[ignore = "needs a running `otto-agents serve --echo`"]
    fn a_feed_lists_the_sessions() {
        let mut feed = SessionFeed::start("test");
        assert!(pump_until(&mut feed, |feed| feed.status() == FeedStatus::Listed));
    }
}
