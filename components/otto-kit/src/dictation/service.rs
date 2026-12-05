//! A dictation run by otto-stt over `org.otto.Dictation1`: the service
//! captures the microphone and sends back live words, band levels and the
//! final text.
//!
//! The D-Bus work runs on a thread of its own with its own small runtime;
//! what the service says comes back on a channel, and a byte on the wake
//! socket tells the app's loop to look.

// Rust guideline compliant 2026-02-21

use std::collections::HashMap;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::sync::{mpsc, Arc};
use std::thread;

use futures_util::StreamExt;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use zbus::zvariant::Value;
use zbus::{MatchRule, MessageStream};

use crate::dbus::dictation::{
    DictationProxy, DictationSessionProxy, Finished, Levels, Words, SERVICE,
};

/// What the service said about the dictation.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Heard {
    /// The text so far: `settled` only grows, `tentative` is replaced.
    Words { settled: String, tentative: String },
    /// Each speech band's level in dB, low to high.
    Levels(Vec<f32>),
    /// The final text; empty when cancelled or nothing was said.
    Finished(String),
    /// The service couldn't be reached or the dictation couldn't start.
    Failed(String),
}

enum Command {
    Stop,
    Cancel,
}

/// One dictation in otto-stt. Dropping it cancels the dictation.
pub(super) struct Client {
    commands: UnboundedSender<Command>,
    pub(super) heard: mpsc::Receiver<Heard>,
}

impl Client {
    /// Asks otto-stt to start listening, in `language` (`auto` or an ISO
    /// 639-1 code), favouring the `vocabulary` names, for `app` (a desktop
    /// id).
    pub(super) fn start(
        language: String,
        vocabulary: Vec<String>,
        app: String,
        wake: Arc<UnixStream>,
    ) -> Self {
        let (commands, commands_rx) = unbounded_channel();
        let (heard_tx, heard) = mpsc::channel();
        thread::Builder::new()
            .name("dictation-dbus".into())
            .spawn(move || {
                let tell = |what: Heard| {
                    if heard_tx.send(what).is_ok() {
                        // A full socket already has a wake-up in it.
                        let _ = (&*wake).write(&[1]);
                    }
                };
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build();
                let result = match runtime {
                    Ok(runtime) => {
                        runtime.block_on(run(&language, vocabulary, &app, commands_rx, &tell))
                    }
                    Err(error) => Err(error.into()),
                };
                if let Err(error) = result {
                    tell(Heard::Failed(error.to_string()));
                }
            })
            .expect("spawning the dictation D-Bus thread");
        Self { commands, heard }
    }

    /// Stops listening; [`Heard::Finished`] follows with the text.
    pub(super) fn stop(&self) {
        let _ = self.commands.send(Command::Stop);
    }

    /// Stops listening and drops the text.
    pub(super) fn cancel(&self) {
        let _ = self.commands.send(Command::Cancel);
    }
}

async fn run(
    language: &str,
    vocabulary: Vec<String>,
    app: &str,
    mut commands: UnboundedReceiver<Command>,
    tell: &impl Fn(Heard),
) -> zbus::Result<()> {
    let connection = zbus::Connection::session().await?;
    // Listen before starting, so nothing the session says early is missed;
    // signals from other dictations are filtered out by path below.
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(SERVICE)?
        .interface("org.otto.Dictation1.Session")?
        .build();
    let mut signals = MessageStream::for_match_rule(rule, &connection, None).await?;

    let manager = DictationProxy::new(&connection).await?;
    let options = HashMap::from([
        ("language", Value::from(language)),
        ("vocabulary", Value::from(vocabulary)),
        ("app", Value::from(app)),
    ]);
    let path = manager.start(options).await?;
    let session = DictationSessionProxy::builder(&connection)
        .path(path.clone())?
        .build()
        .await?;

    loop {
        tokio::select! {
            command = commands.recv() => match command {
                Some(Command::Stop) => session.stop().await?,
                // A dropped client cancels too.
                Some(Command::Cancel) | None => {
                    session.cancel().await?;
                    return Ok(());
                }
            },
            message = signals.next() => {
                let Some(message) = message else {
                    return Err(zbus::Error::Failure("the session bus went away".into()));
                };
                let message = message?;
                if message.header().path().map(|p| p.as_str()) != Some(path.as_str()) {
                    continue;
                }
                if let Some(words) = Words::from_message(message.clone()) {
                    let args = words.args()?;
                    tell(Heard::Words {
                        settled: args.settled,
                        tentative: args.tentative,
                    });
                } else if let Some(levels) = Levels::from_message(message.clone()) {
                    let bands = levels.args()?.bands.into_iter().map(|db| db as f32).collect();
                    tell(Heard::Levels(bands));
                } else if let Some(finished) = Finished::from_message(message) {
                    let text = finished.args()?.text;
                    if text.is_empty() {
                        // A failed dictation finishes empty; say why.
                        let error = manager.error().await.unwrap_or_default();
                        if !error.is_empty() {
                            tell(Heard::Failed(error));
                            return Ok(());
                        }
                    }
                    tell(Heard::Finished(text));
                    return Ok(());
                }
            }
        }
    }
}
