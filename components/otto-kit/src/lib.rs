// A `pub` item nothing outside the crate can reach is an accident: say
// `pub(crate)` or `pub(super)`, so the public API is what lib.rs exports.
#![warn(unreachable_pub)]

#[cfg(feature = "testing")]
pub mod testing;

pub mod accent;
pub mod accessibility;
pub mod app_menu;
pub mod app_runner;
pub mod backdrop;
pub mod balloon;
pub mod clipboard;
pub mod color;
pub mod color_scheme;
pub mod common;
pub mod components;
pub mod controls_side;
/// Typed client proxies for Otto's own `org.otto.*` D-Bus interfaces.
pub use otto_dbus as dbus;
pub mod corners;
pub mod desktop_appearance;
pub mod desktop_entry;
#[cfg(feature = "dictation")]
pub mod dictation;
pub mod dictation_status;
pub mod dnd;
pub mod filetype;
pub mod focus;
pub mod foreign;
pub mod format;
pub mod frosted;
pub mod frosting;
pub mod fs;
pub mod i18n;
pub mod icon_theme;
pub mod icons;
pub mod input;
pub mod key_capture;
pub mod key_combo;
pub mod lottie;
pub mod maximize_button;
pub mod mime_apps;
pub mod permission_store;
pub mod portal_camera;
pub mod portal_file_chooser;
mod portal_runtime;
mod portal_settings;
pub mod power;
pub mod preview;
pub mod protocols;
pub mod qr;
pub mod rendering;
pub mod sound;
pub mod surfaces;
pub mod text_rendering;
pub mod theme;
pub mod tile_decoration;
pub mod trash;
pub mod typography;
pub mod utils;
pub mod wallpaper;
pub mod watch;
pub mod xml;

/// The UI-free base: XDG directories, `file://` URIs, name matching, desktop
/// entry text, the login name and the logging setup live in
/// `otto-foundations`, which programs that do not link the toolkit share;
/// re-exported so apps keep one import path.
pub use otto_foundations::{desktop_file, logging, matching, uri, user, xdg};

// Re-export commonly used items
pub use common::Renderable;
pub use components::container::{
    frame::{Frame, FrameBuilder},
    stack::{Stack, StackDirection},
    traits::{Border, BoxShadow, Container, CornerRadius, EdgeInsets, LayoutConstraints},
};
pub use components::label::{Label, LabelBuilder, TextAlign};
pub use components::layer::{surface::LayerSurface, Layer};
/// Skia, for drawing what the toolkit's own components don't cover. Apps
/// reach it through here instead of depending on `skia-safe` themselves.
pub use skia_safe as skia;
/// A Wayland object's identity, as the toolkit's own API uses it: surfaces are
/// keyed by it throughout, so an application should not have to depend on
/// `wayland-client` to name one.
pub use wayland_client::backend::ObjectId;
// pub use components::menu_bar::{surface::MenuBarSurface, MenuBar, MenuBarItem};
pub use components::window::Window;

// Re-export new surface types
pub use surfaces::{
    BaseWaylandSurface, PopupSurface, SubsurfaceSurface, SurfaceError, ToplevelSurface,
};

// Re-export app framework
pub use app_runner::{
    cmd_held, App, AppContext, AppRunner, AppRunnerWithType, CursorImage, Modifiers,
};

// Re-export cursor shape type for apps
pub use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::Shape as CursorShape;

/// The pointer, keyboard and configure events the toolkit hands an app, through
/// [`App`] and [`Window`]'s callbacks, so an app can name and match them without
/// depending on `smithay-client-toolkit` or `wayland-client` itself.
pub mod events {
    pub use smithay_client_toolkit::seat::keyboard::{KeyEvent, Keysym, Modifiers};
    pub use smithay_client_toolkit::seat::pointer::{
        AxisScroll, PointerEvent, PointerEventKind, BTN_LEFT, BTN_MIDDLE, BTN_RIGHT,
    };
    pub use smithay_client_toolkit::shell::xdg::window::WindowConfigure;
    pub use wayland_client::protocol::wl_keyboard::KeyState;
}

/// Convenience prelude for application development
pub mod prelude {
    pub use crate::accent::current_accent;
    pub use crate::app_runner::{App, AppContext, AppRunner, AppRunnerWithType, Modifiers};
    pub use crate::color_scheme::current_color_scheme;
    pub use crate::common::Renderable;
    pub use crate::components::color_picker::{
        ColorPickerPopup, HexField, Mode as ColorPickerMode, Swatch as ColorSwatch, WellInteraction,
    };
    pub use crate::components::container::stack::StackAlignment;
    pub use crate::components::container::{
        Border, BoxShadow, Container, CornerRadius, EdgeInsets, Frame, FrameBuilder,
        LayoutConstraints, Stack, StackDirection,
    };
    pub use crate::components::context_menu::ContextMenuStyle;
    pub use crate::components::dropdown::{DropdownInteraction, DropdownMenu};
    pub use crate::components::label::{Label, LabelBuilder, TextAlign};
    pub use crate::components::list::{ListLayout, ListRow};
    pub use crate::components::menu_item::{
        MenuItem, MenuItemGroup, MenuItemIcon, MenuItemKind, MenuItemState,
    };
    pub use crate::components::scroll::{ScrollRenderer, ScrollState, ScrollView};
    pub use crate::components::slider::{
        SliderDrag, SliderInteraction, SliderResponse, KNOB_RADIUS as SLIDER_KNOB_RADIUS,
        TRACK_THICKNESS as SLIDER_TRACK_THICKNESS,
    };
    pub use crate::components::source_list::{SourceListItem, SourceListLayout};
    pub use crate::components::text_input::{
        KeyMods, TextInput, TextInputKey, TextInputRenderer, TextInputResponse, TextInputState,
        TextInputStyle,
    };
    // `slider` and `toggle` also export free `draw`/`hit_test*` functions with
    // deliberately plain names — call them namespaced, e.g. `toggle::draw(..)`,
    // rather than importing them into scope, where "draw" would be ambiguous.
    // `dropdown::field` follows the same precedent one level deeper, so the
    // draw/client split stays visible: `dropdown::field::draw(..)`.
    pub use crate::accessibility::{A11yTree, Action, ActionRequest, Role};
    pub use crate::components::toggle::{
        ToggleInteraction, HEIGHT as TOGGLE_HEIGHT, WIDTH as TOGGLE_WIDTH,
    };
    pub use crate::components::window::Window;
    pub use crate::components::{color_picker, dropdown, slider, toggle};
    pub use crate::focus::{draw_focus_ring, FocusId, FocusMove, FocusRing};
    pub use crate::icon_theme::current_icon_theme;
    pub use crate::icons::{named_icon, named_icon_sized};
    pub use crate::theme::ColorScheme;
    pub use crate::theme::Theme;
    pub use crate::typography::{get_font, get_font_with_fallback, styles, TextStyle};
    pub use crate::ObjectId;
    pub use skia_safe::{Canvas, Color, Font, Paint, Rect};
    // Add more common types as needed
}
