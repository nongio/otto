//! The one client of the desktop portal's `org.freedesktop.portal.Camera`
//! in otto-kit: asking for the camera, and the PipeWire connection that
//! shows it once it is granted.
//!
//! Like [`crate::portal_file_chooser`] it goes through the frontend,
//! `org.freedesktop.portal.Desktop`, and listens for the request's answer
//! before asking. The first time an app asks, the portal puts up its own
//! question; after that it answers at once from the permission it keeps.
//!
//! [`spawn`] runs the whole exchange on a thread of its own and hands the
//! answer to a closure there, then wakes the run loop. A granted answer
//! carries the PipeWire connection as a descriptor, for a player to stream
//! the camera from; nothing here reads a frame.

// Rust guideline compliant 2026-02-21

use std::collections::HashMap;
use std::os::fd::OwnedFd;

use futures_util::StreamExt;
use zbus::zvariant::{OwnedValue, Value};
use zbus::Connection;

use crate::dbus::portal_camera::PortalCameraProxy;
use crate::portal_file_chooser::{next_token, request_path, responses_at};

/// What asking for the camera came back with.
#[derive(Debug)]
pub enum CameraAccess {
    /// Granted: a PipeWire connection that shows the cameras and nothing
    /// else.
    Granted(OwnedFd),
    /// The portal has no camera interface, or says there is no camera.
    NoCamera,
    /// The person said no, now or before.
    Refused,
    /// The portal could not be asked, or its answer was unusable.
    Failed(String),
}

/// Ask for the camera on a thread of its own and hand the answer to
/// `on_answer` there; the run loop is woken afterwards whatever it was.
///
/// # Errors
///
/// When the thread cannot be started; `on_answer` is then never called.
pub fn spawn(on_answer: impl FnOnce(CameraAccess) + Send + 'static) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("camera-portal".into())
        .spawn(move || {
            on_answer(ask());
            crate::app_runner::AppContext::request_wakeup();
        })
        .map(|_| ())
}

/// Ask for the camera and block until the portal answers. Never call this
/// on the thread that draws, nor inside an async runtime.
pub fn ask() -> CameraAccess {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(err) => return CameraAccess::Failed(format!("no runtime for the portal: {err}")),
    };
    runtime.block_on(ask_async())
}

async fn ask_async() -> CameraAccess {
    let connection = match Connection::session().await {
        Ok(connection) => connection,
        Err(err) => return CameraAccess::Failed(format!("no session bus: {err}")),
    };
    let Some(unique) = connection.unique_name().map(|name| name.to_string()) else {
        return CameraAccess::Failed("no unique bus name".into());
    };
    let camera = match PortalCameraProxy::new(&connection).await {
        Ok(proxy) => proxy,
        Err(err) => return CameraAccess::Failed(format!("no portal: {err}")),
    };
    // A frontend without the interface fails here too: no camera to offer.
    if !camera.is_camera_present().await.unwrap_or(false) {
        return CameraAccess::NoCamera;
    }

    let token = next_token();
    let path = request_path(&unique, &token);
    let mut responses = match responses_at(&connection, &path).await {
        Ok(responses) => responses,
        Err(err) => return CameraAccess::Failed(format!("cannot watch the request: {err}")),
    };
    let mut options: HashMap<&str, Value<'_>> = HashMap::new();
    options.insert("handle_token", Value::from(token));
    let handle = match camera.access_camera(options).await {
        Ok(handle) => handle,
        Err(err) => return CameraAccess::Failed(format!("AccessCamera failed: {err}")),
    };
    if handle.as_str() != path {
        responses = match responses_at(&connection, handle.as_str()).await {
            Ok(responses) => responses,
            Err(err) => return CameraAccess::Failed(format!("cannot watch the request: {err}")),
        };
    }
    let Some(message) = responses.next().await else {
        return CameraAccess::Failed("the portal closed without answering".into());
    };
    let answer: zbus::Result<(u32, HashMap<String, OwnedValue>)> = message.body().deserialize();
    match answer {
        Ok((0, _)) => {}
        // `1` is the person saying no; `2` the portal ending it, which is
        // how a refusal kept from before comes back.
        Ok((1 | 2, _)) => return CameraAccess::Refused,
        Ok((other, _)) => return CameraAccess::Failed(format!("unknown portal response {other}")),
        Err(err) => return CameraAccess::Failed(format!("malformed Response: {err}")),
    }
    match camera.open_pipe_wire_remote(HashMap::new()).await {
        Ok(fd) => CameraAccess::Granted(fd.into()),
        Err(err) => CameraAccess::Failed(format!("OpenPipeWireRemote failed: {err}")),
    }
}
