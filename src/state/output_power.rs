//! `wlr-output-power-management-unstable-v1`: clients turning displays off
//! and on, the way `wlopm` does and `swayidle` drives it.
//!
//! As in wlroots (sway) and Hyprland, a display set `off` stays off until it
//! is set `on` again — by a client, or by `output <name>|* power on` — and
//! input does not undo it. As in wlroots, one client at a time controls a
//! display: a second control on it fails until the first is destroyed.
//!
//! The idle `screen_off` stage (`crate::idle`) is a second, separate reason
//! for a display to be dark, and input does undo that one. A display is lit
//! when neither holds it off, and its control is told the mode it ends up in.
//! See `specs/lid-power.md#protocols`.

use std::collections::HashSet;

use smithay::output::Output;
use smithay::reexports::wayland_protocols_wlr::output_power_management::v1::server::{
    zwlr_output_power_manager_v1::{self, ZwlrOutputPowerManagerV1},
    zwlr_output_power_v1::{self, Mode, ZwlrOutputPowerV1},
};
use smithay::reexports::wayland_server::{
    protocol::wl_output::WlOutput, Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New,
    Resource, WEnum,
};
use tracing::debug;

use crate::state::{Backend, Otto};

/// The protocol's state: every live control, and the outputs asked to be
/// off.
#[derive(Debug, Default)]
pub struct OutputPowerManagerState {
    controls: Vec<ZwlrOutputPowerV1>,
    /// Output names set `off`, by a client or a command.
    off_by_client: HashSet<String>,
}

impl OutputPowerManagerState {
    /// Whether a client asked for `output` to be off.
    pub fn off_by_client(&self, output: &Output) -> bool {
        self.off_by_client.contains(&output.name())
    }

    /// Tell every control on `output` the mode it is in now.
    pub fn send_mode(&self, output: &Output, lit: bool) {
        let mode = if lit { Mode::On } else { Mode::Off };
        for control in self.controls_on(output) {
            control.mode(mode);
        }
    }

    /// `output` is gone: its controls are no longer valid, and a client's
    /// `off` does not carry over to a display plugged in under its name.
    pub fn output_removed(&mut self, output: &Output) {
        self.off_by_client.remove(&output.name());
        let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.controls)
            .into_iter()
            .partition(|control| control_output(control).is_none_or(|o| &o == output));
        for control in gone {
            control.failed();
        }
        self.controls = kept;
    }

    fn controls_on<'a>(
        &'a self,
        output: &'a Output,
    ) -> impl Iterator<Item = &'a ZwlrOutputPowerV1> + 'a {
        self.controls
            .iter()
            .filter(move |control| control_output(control).as_ref() == Some(output))
    }
}

/// The output a control was made for, while it still exists.
fn control_output(control: &ZwlrOutputPowerV1) -> Option<Output> {
    control.data::<WlOutput>().and_then(Output::from_resource)
}

impl<BackendData: Backend + 'static> GlobalDispatch<ZwlrOutputPowerManagerV1, (), Otto<BackendData>>
    for OutputPowerManagerState
{
    /// Never offered to sandboxed clients (see `src/sandbox.rs`): blanking
    /// the screens is the user's tools' business, not an app's.
    fn can_view(client: Client, _global_data: &()) -> bool {
        !crate::sandbox::is_sandboxed_client(&client)
    }

    fn bind(
        _state: &mut Otto<BackendData>,
        _handle: &DisplayHandle,
        _client: &Client,
        resource: New<ZwlrOutputPowerManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Otto<BackendData>>,
    ) {
        data_init.init(resource, ());
    }
}

impl<BackendData: Backend + 'static> Dispatch<ZwlrOutputPowerManagerV1, (), Otto<BackendData>>
    for OutputPowerManagerState
{
    fn request(
        state: &mut Otto<BackendData>,
        _client: &Client,
        _resource: &ZwlrOutputPowerManagerV1,
        request: zwlr_output_power_manager_v1::Request,
        _data: &(),
        _dhandle: &DisplayHandle,
        data_init: &mut DataInit<'_, Otto<BackendData>>,
    ) {
        match request {
            zwlr_output_power_manager_v1::Request::GetOutputPower { id, output } => {
                let control = data_init.init(id, output.clone());
                // A nested backend has no displays of its own to power, and a
                // virtual output is no display at all.
                let target = Output::from_resource(&output)
                    .filter(|o| state.backend_data.can_power_output(o));
                let Some(target) = target else {
                    control.failed();
                    return;
                };
                // One controller per display, as in wlroots.
                if state
                    .output_power_manager
                    .controls_on(&target)
                    .next()
                    .is_some()
                {
                    control.failed();
                    return;
                }
                let lit = state.output_lit(&target);
                control.mode(if lit { Mode::On } else { Mode::Off });
                state.output_power_manager.controls.push(control);
            }
            zwlr_output_power_manager_v1::Request::Destroy => {}
            _ => {}
        }
    }
}

impl<BackendData: Backend + 'static> Dispatch<ZwlrOutputPowerV1, WlOutput, Otto<BackendData>>
    for OutputPowerManagerState
{
    fn request(
        state: &mut Otto<BackendData>,
        _client: &Client,
        resource: &ZwlrOutputPowerV1,
        request: zwlr_output_power_v1::Request,
        _data: &WlOutput,
        _dhandle: &DisplayHandle,
        _data_init: &mut DataInit<'_, Otto<BackendData>>,
    ) {
        match request {
            zwlr_output_power_v1::Request::SetMode { mode } => {
                let Some(output) = control_output(resource) else {
                    resource.failed();
                    return;
                };
                let on = match mode {
                    WEnum::Value(Mode::On) => true,
                    WEnum::Value(Mode::Off) => false,
                    _ => {
                        resource.post_error(
                            zwlr_output_power_v1::Error::InvalidMode,
                            "unknown power mode",
                        );
                        return;
                    }
                };
                debug!(output = output.name(), on, "output power set by a client");
                state.request_output_power(&output, on);
            }
            zwlr_output_power_v1::Request::Destroy => {}
            _ => {}
        }
    }

    fn destroyed(
        state: &mut Otto<BackendData>,
        _client: smithay::reexports::wayland_server::backend::ClientId,
        resource: &ZwlrOutputPowerV1,
        _data: &WlOutput,
    ) {
        state
            .output_power_manager
            .controls
            .retain(|control| control != resource);
    }
}

impl<BackendData: Backend + 'static> Otto<BackendData> {
    /// Ask for `output` to be on or off, until asked otherwise: what a
    /// client's `set_mode` and `output … power` both do.
    pub fn request_output_power(&mut self, output: &Output, on: bool) {
        let name = output.name();
        if on {
            self.output_power_manager.off_by_client.remove(&name);
        } else {
            self.output_power_manager.off_by_client.insert(name);
        }
        self.apply_output_power(output);
    }
}
