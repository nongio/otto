//! Do Not Disturb, followed from the compositor's `notifications.do_not_disturb`
//! setting over `org.otto.Settings`. Settings and the top bar's bell write
//! it; while it is on, arrivals settle into their stack without opening,
//! except critical ones.

use futures_util::StreamExt;
use otto_kit::dbus::settings::SettingsProxy;
use zbus::zvariant::Value;

use crate::state::SharedState;

const ID: &str = "notifications.do_not_disturb";

/// Follow the setting for as long as the daemon runs. A compositor that
/// restarts is read again when it takes the bus name back.
pub fn follow(state: SharedState) {
    tokio::spawn(async move {
        if let Err(err) = run(&state).await {
            tracing::warn!(%err, "cannot follow Do Not Disturb");
        }
    });
}

async fn run(state: &SharedState) -> zbus::Result<()> {
    let connection = zbus::Connection::session().await?;
    let proxy = SettingsProxy::new(&connection).await?;
    let mut changes = proxy.receive_changed().await?;
    let mut owners = proxy.inner().receive_owner_changed().await?;
    read(&proxy, state).await;
    loop {
        tokio::select! {
            Some(signal) = changes.next() => {
                if signal.args().is_ok_and(|args| args.values.contains_key(ID)) {
                    read(&proxy, state).await;
                }
            }
            Some(owner) = owners.next() => {
                if owner.is_some() {
                    read(&proxy, state).await;
                }
            }
            else => return Ok(()),
        }
    }
}

async fn read(proxy: &SettingsProxy<'_>, state: &SharedState) {
    let on = match proxy.get(ID).await {
        Ok(value) => matches!(unwrap(value.into()), Value::Bool(true)),
        Err(err) => {
            tracing::debug!(%err, "{ID} read failed (no compositor?)");
            return;
        }
    };
    let mut state = state.lock().unwrap();
    if state.do_not_disturb != on {
        tracing::info!(on, "Do Not Disturb");
        state.do_not_disturb = on;
    }
}

fn unwrap(value: Value<'_>) -> Value<'_> {
    match value {
        Value::Value(inner) => unwrap(*inner),
        other => other,
    }
}
