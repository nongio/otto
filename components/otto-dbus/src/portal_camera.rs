//! `org.freedesktop.portal.Camera`: the frontend interface an app asks for
//! the camera through.
//!
//! Served by xdg-desktop-portal itself, which keeps the permission and hands
//! back a PipeWire connection that sees only the cameras. otto-kit calls it
//! from `portal_camera.rs`.

use std::collections::HashMap;

use zbus::zvariant::{OwnedFd, OwnedObjectPath, Value};

/// The well-known bus name.
pub const SERVICE: &str = "org.freedesktop.portal.Desktop";
/// The object path.
pub const PATH: &str = "/org/freedesktop/portal/desktop";

#[zbus::proxy(
    interface = "org.freedesktop.portal.Camera",
    default_service = "org.freedesktop.portal.Desktop",
    default_path = "/org/freedesktop/portal/desktop"
)]
pub trait PortalCamera {
    /// Ask for the camera. The answer comes as the `Response` of the
    /// `org.freedesktop.portal.Request` at the returned path; `handle_token`
    /// in `options` names that path ahead of the call.
    #[zbus(name = "AccessCamera")]
    fn access_camera(&self, options: HashMap<&str, Value<'_>>) -> zbus::Result<OwnedObjectPath>;

    /// A PipeWire connection showing the cameras, once access is granted.
    #[zbus(name = "OpenPipeWireRemote")]
    fn open_pipe_wire_remote(&self, options: HashMap<&str, Value<'_>>) -> zbus::Result<OwnedFd>;

    /// Whether the system has a camera at all.
    #[zbus(property, name = "IsCameraPresent")]
    fn is_camera_present(&self) -> zbus::Result<bool>;
}
