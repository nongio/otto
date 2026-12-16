use otto_kit::accessibility::{A11yTree, Action, ActionRequest, Role};
use otto_kit::power::PowerAction;
use otto_kit::skia::Rect;
use otto_kit::{
    components::context_menu::{ContextMenu, MenuRefresh},
    components::menu_item::{MenuItem as KitMenuItem, MenuItemIcon},
    protocols::otto_surface_style_v1::{BlendMode, ClipMode, ContentsGravity},
    surfaces::LayerShellSurface,
    App, AppContext, ObjectId,
};
use smithay_client_toolkit::{
    seat::keyboard::KeyEvent,
    seat::pointer::{PointerEvent, PointerEventKind},
    shell::xdg::window::WindowConfigure,
    shell::xdg::XdgPositioner,
};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, OnceLock};
use wayland_client::protocol::{wl_keyboard, wl_surface};
use wayland_client::Proxy;
use wayland_protocols::xdg::shell::client::xdg_positioner;
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::Layer,
    zwlr_layer_surface_v1::{Anchor, KeyboardInteractivity},
};

use crate::bar::{LeftPanel, RightPanel};

/// The menu bar's identity for assistive technologies.
const MENUS: otto_kit::focus::FocusId = otto_kit::focus::FocusId::from_raw(0xBA51_0000);
/// The clock's.
const CLOCK: otto_kit::focus::FocusId = otto_kit::focus::FocusId::from_raw(0xBA51_0001);
/// The battery indicator's.
const BATTERY: otto_kit::focus::FocusId = otto_kit::focus::FocusId::from_raw(0xBA51_0002);
/// The keyboard layout indicator's.
const KEYBOARD_LAYOUT: otto_kit::focus::FocusId = otto_kit::focus::FocusId::from_raw(0xBA51_0003);
/// The Otto mark's, which opens the Otto menu.
const OTTO_MENU: otto_kit::focus::FocusId = otto_kit::focus::FocusId::from_raw(0xBA51_0004);

/// The network indicator's.
const NETWORK: otto_kit::focus::FocusId = otto_kit::focus::FocusId::from_raw(0xBA51_0005);

/// The sound indicator's.
const SOUND: otto_kit::focus::FocusId = otto_kit::focus::FocusId::from_raw(0xBA51_0006);
/// The notifications bell's.
const NOTIFICATIONS: otto_kit::focus::FocusId = otto_kit::focus::FocusId::from_raw(0xBA51_0007);

/// One menu's, by its place on the bar.
fn menu_focus(index: usize) -> otto_kit::focus::FocusId {
    otto_kit::focus::FocusId::new(format!("menu-{index}"))
}

/// What to call a tray item that carries no tooltip: the application half of
/// its D-Bus service name, which is usually its binary.
fn tray_name(item: &crate::tray::TrayItem) -> String {
    item.service
        .rsplit('-')
        .next_back()
        .filter(|part| !part.is_empty())
        .unwrap_or(&item.service)
        .to_owned()
}

/// One tray item's.
fn tray_focus(index: usize) -> otto_kit::focus::FocusId {
    otto_kit::focus::FocusId::new(format!("tray-{index}"))
}
use crate::config::*;

/// Tracks which tray icon's context menu is currently open.
struct OpenMenu {
    /// The ContextMenu object managing the popup.
    menu: ContextMenu,
    /// Tray item index that owns this menu.
    tray_index: usize,
    /// Which item's menu this is — how a refetched layout finds it. The
    /// index alone is not enough: it shifts when another item registers.
    service: String,
    item_path: String,
    /// id → label for resolving stale IDs at activation. Shared with the
    /// click handler so a refresh can swap it along with the items.
    id_labels: std::rc::Rc<std::cell::RefCell<HashMap<i32, String>>>,
}

/// The battery's menu while it is open.
struct PowerMenu {
    menu: ContextMenu,
    /// The frequencies as they were when the menu opened. A refresh keeps
    /// these rather than re-reading: a number that twitches under the cursor
    /// every few seconds is harder to read than one that is a moment old.
    cpu: crate::power::Cpu,
}

/// Tracks an open app menu popup from the left panel.
struct OpenAppMenu {
    menu: ContextMenu,
    /// Left panel menu item index (0 = app name, 1+ = menu items).
    item_index: usize,
}

pub struct TopBarApp {
    left_surface: Option<LayerShellSurface>,
    right_surface: Option<LayerShellSurface>,
    _spacer_surface: Option<LayerShellSurface>,
    left: LeftPanel,
    right: RightPanel,
    last_left_width: f32,
    last_right_width: f32,
    /// Width and fractional scale each panel's surface-style size was last set
    /// for. The scale starts as the output's, read at startup, and can still
    /// change once when the surface's preferred scale lands a few frames in,
    /// so a change in either re-applies the size.
    left_style_size: Option<(f32, f64)>,
    right_style_size: Option<(f32, f64)>,
    last_tray_gen: u64,
    last_focus_gen: u64,
    last_appmenu_gen: u64,
    last_power_gen: u64,
    last_menu_gen: u64,
    last_layout_gen: u64,
    /// The notifications bell's generation when last seen.
    last_notifications_gen: u64,
    /// Currently open tray context menu (only one at a time).
    open_menu: Option<OpenMenu>,
    /// Tray index awaiting an async dbusmenu fetch (keeps active highlight).
    pending_menu_index: Option<usize>,
    /// Currently open app menu popup from the left panel.
    open_app_menu: Option<OpenAppMenu>,
    /// Left panel item index awaiting an async submenu fetch.
    pending_app_menu_index: Option<usize>,
    /// `(service, menu_path)` of the app menu the left panel shows.
    app_menu_address: Option<(String, String)>,
    /// The power menu, when the battery indicator has one open.
    open_power_menu: Option<PowerMenu>,
    /// The keyboard layout menu, while it is open.
    open_layout_menu: Option<ContextMenu>,
    /// The notifications menu, while it is open.
    open_notifications_menu: Option<ContextMenu>,
    /// The network menu, while it is open.
    open_network_menu: Option<ContextMenu>,
    /// The open network menu's width: it grows to fit and never narrows
    /// while open, so a scan or a join does not make it jump.
    network_menu_width: f32,
    /// Whether the network menu's Other Networks submenu was open on the
    /// last update, to scan when it opens.
    network_submenu_was_open: bool,
    last_network_gen: u64,
    /// The sound menu, while it is open.
    open_sound_menu: Option<ContextMenu>,
    last_sound_gen: u64,
    /// The Wi-Fi password dialog, while it is up.
    join_dialog: Option<crate::join_dialog::JoinDialog>,
    /// The Otto menu, hanging from the mark at the left end, while it is open.
    open_otto_menu: Option<ContextMenu>,
    /// Whether `open_otto_menu` is the application's menu, under its name,
    /// rather than the Otto menu under the mark.
    app_name_menu_open: bool,
}

impl TopBarApp {
    pub fn new() -> Self {
        Self {
            left_surface: None,
            right_surface: None,
            _spacer_surface: None,
            left: LeftPanel::new(),
            right: RightPanel::new(),
            last_left_width: 0.0,
            last_right_width: 0.0,
            left_style_size: None,
            right_style_size: None,
            last_tray_gen: 0,
            last_focus_gen: 0,
            last_appmenu_gen: 0,
            last_power_gen: 0,
            last_menu_gen: 0,
            last_layout_gen: 0,
            last_notifications_gen: 0,
            open_menu: None,
            pending_menu_index: None,
            open_app_menu: None,
            pending_app_menu_index: None,
            app_menu_address: None,
            open_power_menu: None,
            open_layout_menu: None,
            open_notifications_menu: None,
            open_network_menu: None,
            network_menu_width: 0.0,
            network_submenu_was_open: false,
            last_network_gen: 0,
            open_sound_menu: None,
            last_sound_gen: 0,
            join_dialog: None,
            open_otto_menu: None,
            app_name_menu_open: false,
        }
    }

    fn redraw_left(&self) {
        let Some(ref surface) = self.left_surface else {
            return;
        };
        let left = &self.left;
        surface.draw(|canvas| {
            canvas.clear(otto_kit::skia::Color::TRANSPARENT);
            left.draw(canvas);
        });
        surface.base_surface().wl_surface().commit();
    }

    fn redraw_right(&self) {
        let Some(ref surface) = self.right_surface else {
            return;
        };
        let right = &self.right;
        surface.draw(|canvas| {
            canvas.clear(otto_kit::skia::Color::TRANSPARENT);
            right.draw(canvas);
        });
        surface.base_surface().wl_surface().commit();
    }

    fn apply_surface_style(surface: &LayerShellSurface, gravity: ContentsGravity) {
        let Some(style) = surface.base_surface().surface_style() else {
            return;
        };

        let theme = AppContext::current_theme();
        // Frosted while the desktop frosts its chrome; filled in otherwise.
        let c =
            otto_kit::skia::Color4f::from(otto_kit::frosting::bar_material(theme.material_medium));
        style.set_background_color(c.r as f64, c.g as f64, c.b as f64, c.a as f64);
        style.set_blend_mode(if otto_kit::frosting::enabled() {
            BlendMode::BackgroundBlur
        } else {
            BlendMode::Normal
        });
        style.set_masks_to_bounds(ClipMode::Enabled);
        style.set_corner_radius(otto_kit::corners::radius(BAR_CORNER_RADIUS) as f64);
        style.set_shadow(0.25, 8.0, 0.0, 3.0, 0.0, 0.0, 0.0);
        style.set_contents_gravity(gravity);
    }

    /// Animate the panel's surface-style size; false when there is no style
    /// to set it on yet.
    fn animate_right_size(
        surface: &LayerShellSurface,
        width: f32,
        height: f32,
        scale: f64,
    ) -> bool {
        let Some(style) = surface.base_surface().surface_style() else {
            return false;
        };
        let Some(scene) = AppContext::surface_style_manager() else {
            return false;
        };
        let qh = AppContext::queue_handle();

        let timing = scene.create_timing_function(qh, ());
        // A small settle, not a wobble: the panel resizes on every focus change.
        timing.set_spring(0.2, 0.0);
        let txn = scene.begin_transaction(qh, ());
        txn.set_duration(0.5);
        txn.set_timing_function(&timing);

        // Surface-style geometry is in physical pixels, so it must use the
        // output's fractional scale — the integer buffer scale is 2 on a 1.5x
        // output and would size the panel past its exclusive zone, over the
        // maximized window below.
        style.set_size(width as f64 * scale, height as f64 * scale);

        txn.commit();
        true
    }

    fn update_left_panel(&mut self, animate: bool) {
        let Some(ref surface) = self.left_surface else {
            return;
        };

        let target = self.left.target_width();
        if (target - self.last_left_width).abs() >= 1.0 {
            self.last_left_width = target;
            surface.set_size(target.ceil() as u32, self.left.height as u32);
        }
        if animate && style_size_stale(self.left_style_size, target) {
            let scale = AppContext::fractional_scale();
            if Self::animate_right_size(surface, target, self.left.height, scale) {
                self.left_style_size = Some((target, scale));
            }
        }
        self.left.width = target;
        self.redraw_left();
    }

    fn update_right_panel(&mut self, animate: bool) {
        let Some(ref surface) = self.right_surface else {
            return;
        };

        let target = self.right.target_width();
        if (target - self.last_right_width).abs() >= 1.0 {
            self.last_right_width = target;
            surface.set_size(target.ceil() as u32, self.right.height as u32);
        }
        if animate && style_size_stale(self.right_style_size, target) {
            let scale = AppContext::fractional_scale();
            if Self::animate_right_size(surface, target, self.right.height, scale) {
                self.right_style_size = Some((target, scale));
            }
        }
        self.right.width = target;
        self.redraw_right();
    }

    /// Close any open context menu.
    fn close_menu(&mut self) {
        if let Some(open) = self.open_menu.take() {
            open.menu.hide_animated();
        }
        self.pending_menu_index = None;
        self.right.tray_menu_state.set_active(None);
        // Release keyboard focus
        if let Some(ref surface) = self.right_surface {
            surface.set_keyboard_interactivity(KeyboardInteractivity::None);
        }
        self.redraw_right();
    }

    /// Close any open app menu popup from the left panel.
    fn close_app_menu(&mut self) {
        if let Some(open) = self.open_app_menu.take() {
            open.menu.hide_animated();
        }
        self.pending_app_menu_index = None;
        self.left.menu_state.set_active(None);
        // Release keyboard focus
        if let Some(ref surface) = self.left_surface {
            surface.set_keyboard_interactivity(KeyboardInteractivity::None);
        }
        self.redraw_left();
    }

    fn close_otto_menu(&mut self) {
        if let Some(menu) = self.open_otto_menu.take() {
            menu.hide_animated();
        }
        if let Some(ref surface) = self.left_surface {
            surface.set_keyboard_interactivity(KeyboardInteractivity::None);
        }
        if self.left.logo_active {
            self.left.logo_active = false;
            self.redraw_left();
        }
        if self.app_name_menu_open {
            self.app_name_menu_open = false;
            self.left.menu_state.set_active(None);
            self.redraw_left();
        }
    }

    /// Open the Otto menu (`for_app` false) or the application's menu under
    /// its name, or close it when that one is already open: the same toggle
    /// for a pointer and for a screen reader.
    fn toggle_otto_menu(&mut self, for_app: bool) {
        let was_open = self.open_otto_menu.is_some() && self.app_name_menu_open == for_app;
        self.close_app_menu();
        self.close_otto_menu();
        if !was_open {
            self.show_otto_menu(for_app);
        }
    }

    /// Show the Otto menu under the mark (About, Settings, Log Out), or the
    /// focused application's under its name (Minimize, Quit).
    fn show_otto_menu(&mut self, for_app: bool) {
        let Some(ref surface) = self.left_surface else {
            return;
        };

        let menu = if for_app {
            // Aimed at the window focused now: once this menu is open the
            // bar holds the keyboard. No window, no menu.
            let Some(con_id) = crate::appmenu::focused_con_id() else {
                return;
            };
            ContextMenu::new(app_name_menu_items(&self.left.app_name)).on_item_click(
                move |action_id| match action_id {
                    "minimize" | "quit" => crate::keyboard_layout::run_shell_command(format!(
                        "[con_id={con_id}] {action_id}"
                    )),
                    _ => {}
                },
            )
        } else {
            ContextMenu::new(otto_menu_items()).on_item_click(|action_id| match action_id {
                "update" => {
                    if let Some(release) = crate::update::available() {
                        crate::update::open(&release);
                    }
                }
                "about" => open_settings(&["--pane", "about"]),
                "settings" => open_settings(&[]),
                "restart" => crate::logout::confirm_and_restart(),
                "shutdown" => crate::logout::confirm_and_shut_down(),
                "lock" => crate::logout::lock(),
                "logout" => crate::logout::confirm_and_log_out(),
                // The sleep item's action id is its `PowerAction` name.
                other => {
                    if let Some(sleep) = PowerAction::from_name(other) {
                        crate::logout::power(sleep);
                    }
                }
            })
        };

        let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) else {
            return;
        };
        let style = otto_kit::components::context_menu::ContextMenuStyle::default();
        let state = menu.state();
        let menu_items = state.borrow().items_at_depth(0).to_vec();
        let (menu_w, menu_h) =
            otto_kit::components::context_menu::ContextMenuRenderer::measure_items(
                &menu_items,
                &style,
            );
        positioner.set_size(menu_w as i32, menu_h as i32);
        let (ix, iy, iw, ih) = if for_app {
            let (left, width) = self.left.menu_item_rects()[0];
            (left, 0.0, width, self.left.height)
        } else {
            self.left.logo_rect()
        };
        positioner.set_anchor_rect(ix as i32, iy as i32, iw as i32, ih as i32);
        positioner.set_anchor(xdg_positioner::Anchor::BottomLeft);
        positioner.set_gravity(xdg_positioner::Gravity::BottomRight);
        positioner.set_offset(0, 1);
        positioner.set_constraint_adjustment(
            xdg_positioner::ConstraintAdjustment::SlideX
                | xdg_positioner::ConstraintAdjustment::SlideY
                | xdg_positioner::ConstraintAdjustment::FlipX
                | xdg_positioner::ConstraintAdjustment::FlipY,
        );

        menu.show_for_layer(&surface.layer_surface(), &positioner);
        surface.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        self.open_otto_menu = Some(menu);
        if for_app {
            self.app_name_menu_open = true;
            self.left.menu_state.set_active(Some(0));
        } else {
            self.left.logo_active = true;
        }
        self.redraw_left();
    }

    /// Show a context menu from a pending dbusmenu fetch.
    fn show_pending_menu(&mut self, pending: crate::tray::PendingMenu, tray_index: usize) {
        let Some(ref surface) = self.right_surface else {
            return;
        };

        // Convert dbusmenu items to otto-kit MenuItems
        let kit_items = convert_dbusmenu_items(&pending.layout.items);
        if kit_items.is_empty() {
            return;
        }

        // Create the ContextMenu
        let svc = pending.service.clone();
        let mp = pending.menu_path.clone();

        // Build id→label map for resolving stale IDs at activation time
        let id_labels = std::rc::Rc::new(std::cell::RefCell::new(build_id_label_map(
            &pending.layout.items,
        )));
        let labels_for_click = id_labels.clone();

        let menu = ContextMenu::new(kit_items).on_item_click(move |action_id| {
            if let Ok(id) = action_id.parse::<i32>() {
                let label = labels_for_click
                    .borrow()
                    .get(&id)
                    .cloned()
                    .unwrap_or_default();
                crate::tray::activate_menu_item(&svc, &mp, id, &label);
            }
        });

        // Create positioner: anchor below the tray icon, right-aligned
        if let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) {
            // Measure menu dimensions
            let style = otto_kit::components::context_menu::ContextMenuStyle::default();
            let state = menu.state();
            let items = state.borrow().items_at_depth(0).to_vec();
            let (menu_w, menu_h) =
                otto_kit::components::context_menu::ContextMenuRenderer::measure_items(
                    &items, &style,
                );

            positioner.set_size(menu_w as i32, menu_h as i32);

            // Anchor rect: the tray icon bounding box in the right panel
            if let Some((ix, iy, iw, ih)) = self.right.tray_item_rect(tray_index) {
                positioner.set_anchor_rect(ix as i32, iy as i32, iw as i32, ih as i32);
            } else {
                // Fallback: thin rect at pointer X, full bar height
                positioner.set_anchor_rect(pending.anchor_x, 0, 1, self.right.height as i32);
            }
            // Popup top-right corner aligns to icon bottom-right corner
            positioner.set_anchor(xdg_positioner::Anchor::BottomRight);
            positioner.set_gravity(xdg_positioner::Gravity::BottomLeft);
            positioner.set_offset(0, 1); // Small gap below the bar
            positioner.set_constraint_adjustment(
                xdg_positioner::ConstraintAdjustment::SlideX
                    | xdg_positioner::ConstraintAdjustment::SlideY
                    | xdg_positioner::ConstraintAdjustment::FlipX
                    | xdg_positioner::ConstraintAdjustment::FlipY,
            );

            menu.show_for_layer(&surface.layer_surface(), &positioner);

            // Grab keyboard focus on the layer surface for arrow-key navigation
            surface.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);

            self.open_menu = Some(OpenMenu {
                menu,
                tray_index,
                service: pending.service,
                item_path: pending.item_path,
                id_labels,
            });
        }
    }

    /// Show a submenu popup from the left panel for an app menu item.
    fn show_app_submenu(&mut self, pending: crate::appmenu::PendingSubmenu) {
        let Some(ref surface) = self.left_surface else {
            return;
        };

        // The item_index in pending is relative to the visible menu items
        // (0-based among non-empty visible items). We need to find the
        // children of that top-level item.
        let visible_items: Vec<_> = pending
            .layout
            .items
            .iter()
            .filter(|i| i.visible && !i.label.is_empty())
            .collect();

        let Some(top_item) = visible_items.get(pending.item_index) else {
            return;
        };

        let kit_items = convert_dbusmenu_items(&top_item.children);
        if kit_items.is_empty() {
            return;
        }

        let id_labels = build_id_label_map(&top_item.children);
        // The app this popup was built from: clicks go there even if focus
        // has moved to another app since.
        let service = pending.service.clone();
        let menu_path = pending.menu_path.clone();

        let menu = ContextMenu::new(kit_items).on_item_click(move |action_id| {
            if let Ok(id) = action_id.parse::<i32>() {
                let label = id_labels.get(&id).cloned().unwrap_or_default();
                crate::appmenu::activate_menu_item(&service, &menu_path, id, &label);
            }
        });

        if let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) {
            let style = otto_kit::components::context_menu::ContextMenuStyle::default();
            let state = menu.state();
            let items = state.borrow().items_at_depth(0).to_vec();
            let (menu_w, menu_h) =
                otto_kit::components::context_menu::ContextMenuRenderer::measure_items(
                    &items, &style,
                );

            positioner.set_size(menu_w as i32, menu_h as i32);
            positioner.set_anchor_rect(pending.anchor_x, self.left.height as i32, 1, 1);
            positioner.set_anchor(xdg_positioner::Anchor::BottomLeft);
            positioner.set_gravity(xdg_positioner::Gravity::BottomRight);
            positioner.set_offset(0, 1); // Small gap below the bar
            positioner.set_constraint_adjustment(
                xdg_positioner::ConstraintAdjustment::SlideX
                    | xdg_positioner::ConstraintAdjustment::SlideY
                    | xdg_positioner::ConstraintAdjustment::FlipX
                    | xdg_positioner::ConstraintAdjustment::FlipY,
            );

            let item_index = pending.item_index;
            menu.show_for_layer(&surface.layer_surface(), &positioner);

            // Grab keyboard focus on the layer surface for arrow-key navigation
            surface.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);

            self.open_app_menu = Some(OpenAppMenu { menu, item_index });
        }
    }

    /// Close the power menu, if one is open.
    fn close_power_menu(&mut self) {
        if let Some(open) = self.open_power_menu.take() {
            open.menu.hide_animated();
        }
        if let Some(ref surface) = self.right_surface {
            surface.set_keyboard_interactivity(KeyboardInteractivity::None);
        }
        if self.right.battery_active {
            self.right.battery_active = false;
            self.redraw_right();
        }
    }

    /// Show the battery's menu, with the CPU's frequencies as they are now.
    fn show_power_menu(&mut self, cpu: crate::power::Cpu) {
        let Some(ref surface) = self.right_surface else {
            return;
        };
        let items = power_menu_items(&cpu);
        if items.is_empty() {
            return;
        }

        let menu = ContextMenu::new(items).on_item_click(move |action_id| {
            if let Some(id) = action_id.strip_prefix("profile:") {
                crate::power::activate_profile(id);
            } else if action_id == "settings" {
                open_settings(&[]);
            }
        });

        let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) else {
            return;
        };
        let style = otto_kit::components::context_menu::ContextMenuStyle::default();
        let state = menu.state();
        let menu_items = state.borrow().items_at_depth(0).to_vec();
        let (menu_w, menu_h) =
            otto_kit::components::context_menu::ContextMenuRenderer::measure_items(
                &menu_items,
                &style,
            );
        positioner.set_size(menu_w as i32, menu_h as i32);

        if let Some((ix, iy, iw, ih)) = self.right.battery_pill_rect() {
            positioner.set_anchor_rect(ix as i32, iy as i32, iw as i32, ih as i32);
        } else {
            return;
        }
        positioner.set_anchor(xdg_positioner::Anchor::BottomRight);
        positioner.set_gravity(xdg_positioner::Gravity::BottomLeft);
        positioner.set_offset(0, 1);
        positioner.set_constraint_adjustment(
            xdg_positioner::ConstraintAdjustment::SlideX
                | xdg_positioner::ConstraintAdjustment::SlideY
                | xdg_positioner::ConstraintAdjustment::FlipX
                | xdg_positioner::ConstraintAdjustment::FlipY,
        );

        menu.show_for_layer(&surface.layer_surface(), &positioner);
        surface.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        self.open_power_menu = Some(PowerMenu { menu, cpu });
        self.right.battery_active = true;
        self.redraw_right();
    }

    fn close_network_menu(&mut self) {
        if let Some(menu) = self.open_network_menu.take() {
            menu.hide_animated();
            crate::network::menu_closed();
        }
        self.network_menu_width = 0.0;
        if let Some(ref surface) = self.right_surface {
            surface.set_keyboard_interactivity(KeyboardInteractivity::None);
        }
        if self.right.network_active {
            self.right.network_active = false;
            self.redraw_right();
        }
    }

    /// Open the network menu, or close it when it is open: the same toggle
    /// for a pointer and for a screen reader.
    fn toggle_network_menu(&mut self) {
        let was_open = self.open_network_menu.is_some();
        self.close_menu();
        self.close_power_menu();
        self.close_layout_menu();
        self.close_notifications_menu();
        self.close_network_menu();
        if !was_open {
            crate::network::scan_soon();
            self.show_network_menu();
        }
    }

    /// Show the network menu: the Wi-Fi switch, the networks in range, the
    /// wired devices, the VPNs, and the way to Settings.
    fn show_network_menu(&mut self) {
        let Some(ref surface) = self.right_surface else {
            return;
        };
        let Some((ix, iy, iw, ih)) = self.right.network_pill_rect() else {
            return;
        };
        let items = network_menu_items();
        if items.is_empty() {
            return;
        }
        let mut style = otto_kit::components::context_menu::ContextMenuStyle::default();
        // Wide enough for a network's name, its note and its details, so the
        // usual list fits without the menu changing width as it fills in.
        let width = network_menu_width(&items, &style).max(self.network_menu_width);
        self.network_menu_width = width;
        style.width = Some(width);
        let menu = ContextMenu::new(items)
            .with_style(style.clone())
            .on_item_click(|action_id| {
                if action_id == "settings" {
                    open_settings(&["--pane", "network"]);
                } else {
                    crate::network::activate(action_id);
                }
            });

        let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) else {
            return;
        };
        let state = menu.state();
        let menu_items = state.borrow().items_at_depth(0).to_vec();
        let (menu_w, menu_h) =
            otto_kit::components::context_menu::ContextMenuRenderer::measure_items(
                &menu_items,
                &style,
            );
        positioner.set_size(menu_w as i32, menu_h as i32);
        positioner.set_anchor_rect(ix as i32, iy as i32, iw as i32, ih as i32);
        positioner.set_anchor(xdg_positioner::Anchor::BottomRight);
        positioner.set_gravity(xdg_positioner::Gravity::BottomLeft);
        positioner.set_offset(0, 1);
        positioner.set_constraint_adjustment(
            xdg_positioner::ConstraintAdjustment::SlideX
                | xdg_positioner::ConstraintAdjustment::SlideY
                | xdg_positioner::ConstraintAdjustment::FlipX
                | xdg_positioner::ConstraintAdjustment::FlipY,
        );

        menu.show_for_layer(&surface.layer_surface(), &positioner);
        surface.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        self.open_network_menu = Some(menu);
        self.right.network_active = true;
        self.redraw_right();
    }

    /// NetworkManager changed under an open network menu: a scan found a
    /// network, the tick moved. Redrawn in place, or shown again at its new
    /// size when lines came or went. A menu whose indicator went away closes
    /// with it.
    fn refresh_network_menu(&mut self) {
        let Some(menu) = self.open_network_menu.as_ref() else {
            return;
        };
        if !crate::network::visible() {
            self.close_network_menu();
            return;
        }
        let items = network_menu_items();
        let style = otto_kit::components::context_menu::ContextMenuStyle::default();
        let wanted = network_menu_width(&items, &style);
        if wanted > self.network_menu_width {
            self.network_menu_width = wanted;
            menu.set_width(Some(wanted));
        }
        if let MenuRefresh::Resized = menu.refresh(items) {
            // Reopened at the width it has grown to, not its first one.
            let width = self.network_menu_width;
            self.close_network_menu();
            self.network_menu_width = width;
            self.show_network_menu();
        }
    }

    fn close_sound_menu(&mut self) {
        if let Some(menu) = self.open_sound_menu.take() {
            menu.hide_animated();
        }
        if let Some(ref surface) = self.right_surface {
            surface.set_keyboard_interactivity(KeyboardInteractivity::None);
        }
        if self.right.sound_active {
            self.right.sound_active = false;
            self.redraw_right();
        }
    }

    /// Open the sound menu, or close it when it is open: the same toggle for
    /// a pointer and for a screen reader.
    fn toggle_sound_menu(&mut self) {
        let was_open = self.open_sound_menu.is_some();
        self.close_menu();
        self.close_power_menu();
        self.close_layout_menu();
        self.close_notifications_menu();
        self.close_network_menu();
        self.close_sound_menu();
        if !was_open {
            self.show_sound_menu();
        }
    }

    /// Show the sound menu: output, input, the apps playing, and the way to
    /// the Mixer app.
    fn show_sound_menu(&mut self) {
        let Some(ref surface) = self.right_surface else {
            return;
        };
        let Some((ix, iy, iw, ih)) = self.right.sound_pill_rect() else {
            return;
        };
        let items = crate::sound::menu_items(&crate::sound::snapshot());
        let menu = ContextMenu::new(items)
            .on_item_click(|action_id| match crate::sound::activate(action_id) {
                Some(crate::sound::Launch::Mixer) => {
                    let (program, args) = crate::sound::audio_app();
                    spawn_detached(program, args);
                }
                Some(crate::sound::Launch::DictationSettings) => {
                    open_settings(&["--pane", "dictation"]);
                }
                None => {}
            })
            .on_slider(crate::sound::slider_changed);

        let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) else {
            return;
        };
        let style = otto_kit::components::context_menu::ContextMenuStyle::default();
        let state = menu.state();
        let menu_items = state.borrow().items_at_depth(0).to_vec();
        let (menu_w, menu_h) =
            otto_kit::components::context_menu::ContextMenuRenderer::measure_items(
                &menu_items,
                &style,
            );
        positioner.set_size(menu_w as i32, menu_h as i32);
        positioner.set_anchor_rect(ix as i32, iy as i32, iw as i32, ih as i32);
        positioner.set_anchor(xdg_positioner::Anchor::BottomRight);
        positioner.set_gravity(xdg_positioner::Gravity::BottomLeft);
        positioner.set_offset(0, 1);
        positioner.set_constraint_adjustment(
            xdg_positioner::ConstraintAdjustment::SlideX
                | xdg_positioner::ConstraintAdjustment::SlideY
                | xdg_positioner::ConstraintAdjustment::FlipX
                | xdg_positioner::ConstraintAdjustment::FlipY,
        );

        menu.show_for_layer(&surface.layer_surface(), &positioner);
        surface.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        self.open_sound_menu = Some(menu);
        self.right.sound_active = true;
        self.redraw_right();
    }

    /// The graph changed under an open sound menu: a volume moved, an app
    /// started playing. Redrawn in place, or shown again at its new size
    /// when rows came or went. A menu whose indicator went away closes with
    /// it.
    fn refresh_sound_menu(&mut self) {
        let Some(menu) = self.open_sound_menu.as_ref() else {
            return;
        };
        if !crate::sound::visible() {
            self.close_sound_menu();
            return;
        }
        let items = crate::sound::menu_items(&crate::sound::snapshot());
        if let MenuRefresh::Resized = menu.refresh(items) {
            self.close_sound_menu();
            self.show_sound_menu();
        }
    }

    /// Open the password dialog for `purpose`. Only called with none up:
    /// the next question waits in its queue until this one ends.
    fn open_join_dialog(&mut self, purpose: crate::join_dialog::Purpose) {
        self.close_network_menu();
        let mut dialog = crate::join_dialog::JoinDialog::new(purpose);
        if dialog.show() {
            self.join_dialog = Some(dialog);
        } else {
            // No card: end it as cancelled at once, so an agent's question
            // is answered rather than left waiting, and the bar's keys are
            // not held for a dialog nobody can see.
            let outcome = dialog.finish(false);
            self.finish_join_dialog(outcome);
        }
    }

    /// The dialog ended: join, answer the agent, or let it go.
    fn finish_join_dialog(&mut self, outcome: crate::join_dialog::Outcome) {
        use crate::join_dialog::{Outcome, Purpose};
        self.join_dialog = None;
        match outcome {
            Outcome::Join {
                purpose,
                name,
                key,
                password,
            } => match purpose {
                Purpose::Join { device, network } => {
                    crate::network::join_with_password(device, network, password)
                }
                Purpose::Hidden { device } => {
                    crate::network::join_hidden(device, name, key, password)
                }
                Purpose::Agent { reply, .. } => {
                    let _ = reply.send(Some(password));
                }
            },
            Outcome::Cancel(Purpose::Agent { reply, .. }) => {
                let _ = reply.send(None);
            }
            Outcome::Cancel(_) => {}
        }
    }

    fn close_layout_menu(&mut self) {
        if let Some(menu) = self.open_layout_menu.take() {
            menu.hide_animated();
        }
        if let Some(ref surface) = self.right_surface {
            surface.set_keyboard_interactivity(KeyboardInteractivity::None);
        }
        if self.right.keyboard_active {
            self.right.keyboard_active = false;
            self.redraw_right();
        }
    }

    fn close_notifications_menu(&mut self) {
        if let Some(menu) = self.open_notifications_menu.take() {
            menu.hide_animated();
        }
        if let Some(ref surface) = self.right_surface {
            surface.set_keyboard_interactivity(KeyboardInteractivity::None);
        }
        if self.right.notifications_active {
            self.right.notifications_active = false;
            self.redraw_right();
        }
    }

    /// Open the notifications menu, or close it when it is open: the same
    /// toggle for a pointer and for a screen reader.
    fn toggle_notifications_menu(&mut self) {
        let was_open = self.open_notifications_menu.is_some();
        self.close_menu();
        self.close_power_menu();
        self.close_layout_menu();
        self.close_network_menu();
        self.close_sound_menu();
        self.close_notifications_menu();
        if !was_open {
            self.show_notifications_menu();
        }
    }

    /// Show the notifications menu: Do Not Disturb, then the way to the
    /// notification settings.
    fn show_notifications_menu(&mut self) {
        let Some(ref surface) = self.right_surface else {
            return;
        };
        let Some((ix, iy, iw, ih)) = self.right.notifications_pill_rect() else {
            return;
        };
        let with_settings = !battery_config().settings_command.is_empty();
        let menu = ContextMenu::new(crate::notifications::menu_items(with_settings)).on_item_click(
            |action_id| match crate::notifications::action(action_id) {
                Some(crate::notifications::Action::ToggleDoNotDisturb) => {
                    crate::notifications::set_do_not_disturb(
                        !crate::notifications::do_not_disturb(),
                    );
                }
                Some(crate::notifications::Action::Settings) => {
                    open_settings(&["--pane", "notifications"]);
                }
                None => {}
            },
        );

        let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) else {
            return;
        };
        let style = otto_kit::components::context_menu::ContextMenuStyle::default();
        let state = menu.state();
        let menu_items = state.borrow().items_at_depth(0).to_vec();
        let (menu_w, menu_h) =
            otto_kit::components::context_menu::ContextMenuRenderer::measure_items(
                &menu_items,
                &style,
            );
        positioner.set_size(menu_w as i32, menu_h as i32);
        positioner.set_anchor_rect(ix as i32, iy as i32, iw as i32, ih as i32);
        positioner.set_anchor(xdg_positioner::Anchor::BottomRight);
        positioner.set_gravity(xdg_positioner::Gravity::BottomLeft);
        positioner.set_offset(0, 1);
        positioner.set_constraint_adjustment(
            xdg_positioner::ConstraintAdjustment::SlideX
                | xdg_positioner::ConstraintAdjustment::SlideY
                | xdg_positioner::ConstraintAdjustment::FlipX
                | xdg_positioner::ConstraintAdjustment::FlipY,
        );

        menu.show_for_layer(&surface.layer_surface(), &positioner);
        surface.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        self.open_notifications_menu = Some(menu);
        self.right.notifications_active = true;
        self.redraw_right();
    }

    /// Do Not Disturb or the setting changed under an open notifications
    /// menu: move the tick, or close the menu with its bell.
    fn refresh_notifications_menu(&mut self) {
        let Some(menu) = self.open_notifications_menu.as_ref() else {
            return;
        };
        if !crate::notifications::visible() {
            self.close_notifications_menu();
            return;
        }
        let with_settings = !battery_config().settings_command.is_empty();
        if let MenuRefresh::Resized = menu.refresh(crate::notifications::menu_items(with_settings))
        {
            self.close_notifications_menu();
            self.show_notifications_menu();
        }
    }

    /// Show the keyboard layout menu: the layouts, the active one ticked,
    /// then the way to the keyboard settings.
    fn show_layout_menu(&mut self) {
        let Some(ref surface) = self.right_surface else {
            return;
        };
        let Some(layouts) = crate::keyboard_layout::layouts() else {
            return;
        };
        let Some((ix, iy, iw, ih)) = self.right.keyboard_pill_rect() else {
            return;
        };

        let menu = ContextMenu::new(layout_menu_items(&layouts)).on_item_click(|action_id| {
            if let Some(index) = action_id
                .strip_prefix("layout:")
                .and_then(|i| i.parse::<usize>().ok())
            {
                crate::keyboard_layout::switch_to(index);
            } else if action_id == "settings" {
                open_settings(&["--pane", "keyboard"]);
            }
        });

        let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) else {
            return;
        };
        let style = otto_kit::components::context_menu::ContextMenuStyle::default();
        let state = menu.state();
        let menu_items = state.borrow().items_at_depth(0).to_vec();
        let (menu_w, menu_h) =
            otto_kit::components::context_menu::ContextMenuRenderer::measure_items(
                &menu_items,
                &style,
            );
        positioner.set_size(menu_w as i32, menu_h as i32);
        positioner.set_anchor_rect(ix as i32, iy as i32, iw as i32, ih as i32);
        positioner.set_anchor(xdg_positioner::Anchor::BottomRight);
        positioner.set_gravity(xdg_positioner::Gravity::BottomLeft);
        positioner.set_offset(0, 1);
        positioner.set_constraint_adjustment(
            xdg_positioner::ConstraintAdjustment::SlideX
                | xdg_positioner::ConstraintAdjustment::SlideY
                | xdg_positioner::ConstraintAdjustment::FlipX
                | xdg_positioner::ConstraintAdjustment::FlipY,
        );

        menu.show_for_layer(&surface.layer_surface(), &positioner);
        surface.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        self.open_layout_menu = Some(menu);
        self.right.keyboard_active = true;
        self.redraw_right();
    }

    /// The layouts changed under an open layout menu: move the tick, or
    /// reopen at the new size when a layout came or went. A menu whose
    /// indicator went away (the setting turned off) closes with it.
    fn refresh_layout_menu(&mut self) {
        let Some(menu) = self.open_layout_menu.as_ref() else {
            return;
        };
        let layouts = crate::keyboard_layout::layouts();
        let Some(layouts) = layouts.filter(|_| crate::keyboard_layout::visible()) else {
            self.close_layout_menu();
            return;
        };
        if let MenuRefresh::Resized = menu.refresh(layout_menu_items(&layouts)) {
            self.close_layout_menu();
            self.show_layout_menu();
        }
    }

    /// The battery or a profile changed under an open power menu: move the
    /// tick, update the charge line.
    fn refresh_power_menu(&mut self) {
        let Some(open) = self.open_power_menu.as_ref() else {
            return;
        };
        // The governor is re-read — a profile switch changes it, and the line
        // saying "powersave" under a tick on Performance would contradict
        // itself. Only the frequencies keep their snapshot.
        let mut cpu = crate::power::cpu();
        cpu.avg_ghz = open.cpu.avg_ghz;
        cpu.max_ghz = open.cpu.max_ghz;
        cpu.cores = open.cpu.cores;

        match open.menu.refresh(power_menu_items(&cpu)) {
            MenuRefresh::Redrawn | MenuRefresh::NotShown => {}
            // A line appeared or went — the time estimate arriving after the
            // cable moved, say. Reopen at the new size, where it was.
            MenuRefresh::Resized => {
                let snapshot = open.cpu.clone();
                self.close_power_menu();
                self.show_power_menu(snapshot);
            }
        }
    }

    /// A tray item refetched its menu. If it is the one open, show the new
    /// items in place; the refetch already refreshed the cache for next time.
    fn refresh_tray_menu(&mut self, pending: crate::tray::PendingMenu) {
        let Some(open) = self.open_menu.as_ref() else {
            return;
        };
        if open.service != pending.service || open.item_path != pending.item_path {
            return;
        }

        let items = convert_dbusmenu_items(&pending.layout.items);
        if items.is_empty() {
            // The applet emptied its menu. Nothing left to show.
            self.close_menu();
            return;
        }
        *open.id_labels.borrow_mut() = build_id_label_map(&pending.layout.items);

        let outcome = open.menu.refresh(items);
        tracing::debug!("tray menu of {} refreshed: {outcome:?}", pending.service);
        match outcome {
            MenuRefresh::Redrawn | MenuRefresh::NotShown => {}
            // The list grew or shrank — a network appeared. A popup cannot
            // change size in place, so it is shown again at the new one, in
            // the same spot.
            MenuRefresh::Resized => {
                let tray_index = open.tray_index;
                self.close_menu();
                self.right.tray_menu_state.set_active(Some(tray_index));
                self.show_pending_menu(pending, tray_index);
            }
        }
    }

    /// Handle a click on the right panel (tray icons).
    fn handle_right_click(&mut self, event: &PointerEvent) {
        let x = event.position.0 as f32;

        // The layout indicator, like the battery, owns its slice of the panel.
        if self.right.sound_at(x) {
            self.toggle_sound_menu();
            return;
        }
        self.close_sound_menu();

        if self.right.network_at(x) {
            self.toggle_network_menu();
            return;
        }
        self.close_network_menu();

        if self.right.notifications_at(x) {
            self.toggle_notifications_menu();
            return;
        }
        self.close_notifications_menu();

        if self.right.keyboard_at(x) {
            let was_open = self.open_layout_menu.is_some();
            self.close_menu();
            self.close_power_menu();
            self.close_layout_menu();
            if !was_open {
                self.show_layout_menu();
            }
            return;
        }
        self.close_layout_menu();

        // The battery owns its slice of the panel, so a click there is never
        // also a click on the tray icon beside it.
        if self.right.battery_at(x) {
            let was_open = self.open_power_menu.is_some();
            self.close_menu();
            self.close_power_menu();
            if !was_open && battery_config().menu {
                self.show_power_menu(crate::power::cpu());
            }
            return;
        }
        self.close_power_menu();

        let hit = self.right.tray_item_at(x);

        if let Some(index) = hit {
            let already_open = self
                .open_menu
                .as_ref()
                .map(|m| m.tray_index == index)
                .unwrap_or(false);

            if already_open {
                self.close_menu();
            } else {
                self.close_menu();
                self.right.tray_menu_state.set_active(Some(index));
                self.pending_menu_index = Some(index);
                self.redraw_right();
                crate::tray::context_menu_item(index, x as i32, event.position.1 as i32);
            }
        } else {
            self.close_menu();
        }
    }

    /// Handle left-click on the right panel: call SNI Activate.
    fn handle_right_left_click(&mut self, event: &PointerEvent) {
        let x = event.position.0 as f32;
        if let Some(index) = self.right.tray_item_at(x) {
            crate::tray::activate_item(index, x as i32, event.position.1 as i32);
        }
        self.close_menu();
    }

    /// Handle middle-click on the right panel: call SNI SecondaryActivate.
    fn handle_right_middle_click(&mut self, event: &PointerEvent) {
        let x = event.position.0 as f32;
        if self.right.sound_at(x) {
            crate::sound::toggle_mute();
            return;
        }
        if let Some(index) = self.right.tray_item_at(x) {
            crate::tray::secondary_activate_item(index, x as i32, event.position.1 as i32);
        }
    }

    /// Handle a click on the left panel (app menu items).
    fn handle_left_click(&mut self, event: &PointerEvent) {
        let x = event.position.0 as f32;
        if self.left.logo_at(x) {
            self.toggle_otto_menu(false);
            return;
        }
        let hit = self.left.menu_item_at(x);
        let Some(index) = hit else {
            self.close_otto_menu();
            self.close_app_menu();
            return;
        };

        // `open_menu_at` closes whatever else is open itself, after it has
        // seen whether this item's own menu was the open one: closing first
        // would make a second click on the app's name open it again.
        self.open_menu_at(index);
    }

    /// Which left-panel item's menu is open or on its way: `None` for the
    /// Otto mark, `Some(index)` for a menu bar item (0 is the app's name).
    fn open_left_item(&self) -> Option<Option<usize>> {
        if self.open_otto_menu.is_some() {
            return Some(self.app_name_menu_open.then_some(0));
        }
        let open = self
            .open_app_menu
            .as_ref()
            .map(|m| m.item_index)
            .or(self.pending_app_menu_index)?;
        Some(Some(open + 1))
    }

    /// The pointer moved over the left panel. While one of its menus is
    /// open, passing over another item opens that one instead, as a menu bar
    /// does: one click opens the bar, and the pointer walks it from there.
    fn handle_left_motion(&mut self, x: f32) {
        let Some(open) = self.open_left_item() else {
            return;
        };
        let under = if self.left.logo_at(x) {
            None
        } else {
            match self.left.menu_item_at(x) {
                Some(index) => Some(index),
                None => return,
            }
        };
        if under == open {
            return;
        }
        match under {
            None => self.toggle_otto_menu(false),
            Some(index) => self.open_menu_at(index),
        }
    }

    /// Open (or close) the menu at `index` on the left panel.
    ///
    /// Shared with the accessibility action so a screen reader's click and a
    /// pointer's are the same thing, down to the toggle when the menu already
    /// open is clicked again.
    fn open_menu_at(&mut self, index: usize) {
        // Index 0 is the app name: its menu is Otto's, not the app's.
        if index == 0 {
            self.toggle_otto_menu(true);
            return;
        }
        self.close_otto_menu();

        // Menu item indices are 1-based in the left panel MenuBar;
        // the dbusmenu top-level item index is (index - 1).
        let menu_index = index - 1;

        let already_open = self
            .open_app_menu
            .as_ref()
            .map(|m| m.item_index == menu_index)
            .unwrap_or(false);

        if already_open {
            self.close_app_menu();
        } else {
            self.close_app_menu();
            self.left.menu_state.set_active(Some(index));
            self.pending_app_menu_index = Some(menu_index);
            self.redraw_left();

            // Compute anchor_x for the popup position
            let anchor_x = self.left.item_anchor_x(index);
            crate::appmenu::fetch_submenu_for_item(menu_index, anchor_x as i32);
        }
    }
}

impl App for TopBarApp {
    fn on_app_ready(&mut self, _ctx: &AppContext) -> Result<(), Box<dyn std::error::Error>> {
        // Invisible spacer spanning the full top edge — its only job is to
        // reserve exclusive space so maximized windows are pushed down.
        // We cannot use the left or right panel for this because they are
        // corner-anchored, and Smithay applies exclusive zones from both
        // edges of a corner anchor.
        let spacer = LayerShellSurface::with_anchor(
            Layer::Top,
            "otto-topbar-spacer",
            0, // fill width
            1, // minimal height (transparent)
            Some(Anchor::Top | Anchor::Left | Anchor::Right),
            Some(BAR_HEIGHT as i32 + BAR_MARGIN_TOP),
        )?;
        spacer.set_keyboard_interactivity(KeyboardInteractivity::None);

        // Left panel: app name + menus, anchored top-left (no exclusive zone)
        let left = LayerShellSurface::with_anchor(
            Layer::Top,
            "otto-topbar-left",
            LEFT_WIDTH,
            BAR_HEIGHT,
            Some(Anchor::Top | Anchor::Left),
            None,
        )?;
        left.set_margin(BAR_MARGIN_TOP, 0, 0, BAR_MARGIN_SIDE);
        left.set_keyboard_interactivity(KeyboardInteractivity::None);
        Self::apply_surface_style(&left, ContentsGravity::TopLeft); // TopLeft

        // Right panel: tray + clock, anchored top-right (no exclusive zone)
        let right = LayerShellSurface::with_anchor(
            Layer::Top,
            "otto-topbar-right",
            RIGHT_WIDTH,
            BAR_HEIGHT,
            Some(Anchor::Top | Anchor::Right),
            None,
        )?;
        right.set_margin(BAR_MARGIN_TOP, BAR_MARGIN_SIDE, 0, 0);
        right.set_keyboard_interactivity(KeyboardInteractivity::None);
        Self::apply_surface_style(&right, ContentsGravity::TopRight); // TopRight

        self.left_surface = Some(left);
        self.right_surface = Some(right);

        // Both panels, separately: they are two surfaces, and the menus and
        // the status area are two different things to read. Nothing is built
        // until an assistive technology attaches.
        for surface in [self.left_surface.as_ref(), self.right_surface.as_ref()]
            .into_iter()
            .flatten()
        {
            AppContext::enable_accessibility(&surface.wl_surface().id());
        }
        self._spacer_surface = Some(spacer);

        crate::tray::spawn_tray_watcher();
        otto_kit::utils::focus_watcher::spawn_focus_watcher();
        crate::appmenu::spawn_appmenu_registrar();
        crate::power::spawn_power_watcher();
        crate::keyboard_layout::spawn_watcher();
        crate::notifications::spawn_watcher();
        crate::network::spawn_watcher();
        crate::sound::spawn_watcher();
        crate::clock::spawn_watcher();

        Ok(())
    }

    fn on_theme_changed(&mut self, _ctx: &AppContext) {
        if let Some(dialog) = self.join_dialog.as_mut() {
            dialog.redraw();
        }
        // The panel background lives in the surface style, set once at startup
        // — before the portal watcher has answered. Re-apply it, and repaint so
        // text and icons pick up the new palette too.
        if let Some(ref left) = self.left_surface {
            Self::apply_surface_style(left, ContentsGravity::TopLeft);
        }
        if let Some(ref right) = self.right_surface {
            Self::apply_surface_style(right, ContentsGravity::TopRight);
        }
        // The panel styles carry the theme's text and icon tones, and they too
        // were built before the watcher answered.
        self.left.update_style();
        self.right.update_style();
        self.redraw_left();
        self.redraw_right();
    }

    fn on_configure_layer(&mut self, _ctx: &AppContext, _width: i32, _height: i32, _serial: u32) {
        // Configure fires for each layer surface (spacer, left, right, the
        // join dialog). We use fixed dimensions, so just redraw on any
        // configure. A layer surface has no buffer to draw into before its
        // first configure, so this is the dialog's first real paint.
        self.right.clock.tick();
        self.update_left_panel(false);
        self.update_right_panel(false);
        if let Some(dialog) = self.join_dialog.as_mut() {
            dialog.redraw();
        }
    }

    fn on_configure(&mut self, _ctx: &AppContext, _configure: WindowConfigure, _serial: u32) {}

    fn on_keyboard_event(
        &mut self,
        _ctx: &AppContext,
        key: u32,
        state: wl_keyboard::KeyState,
        _serial: u32,
    ) {
        // The password dialog takes its keys through `on_key_event`.
        if self.join_dialog.is_some() {
            return;
        }
        // Forward to open tray context menu
        if let Some(ref mut open) = self.open_menu {
            open.menu.handle_key(key, state);
            if !open.menu.is_visible() {
                self.close_menu();
            }
            return;
        }

        // Forward to the power menu: Escape closes it, arrows move through it.
        if let Some(ref mut open) = self.open_power_menu {
            open.menu.handle_key(key, state);
            if !open.menu.is_visible() {
                self.close_power_menu();
            }
            return;
        }

        if let Some(ref mut menu) = self.open_layout_menu {
            menu.handle_key(key, state);
            if !menu.is_visible() {
                self.close_layout_menu();
            }
            return;
        }

        if let Some(ref mut menu) = self.open_notifications_menu {
            menu.handle_key(key, state);
            if !menu.is_visible() {
                self.close_notifications_menu();
            }
            return;
        }

        if let Some(ref mut menu) = self.open_network_menu {
            menu.handle_key(key, state);
            if !menu.is_visible() {
                self.close_network_menu();
            }
            return;
        }

        if let Some(ref mut menu) = self.open_sound_menu {
            menu.handle_key(key, state);
            if !menu.is_visible() {
                self.close_sound_menu();
            }
            return;
        }

        if let Some(ref mut menu) = self.open_otto_menu {
            menu.handle_key(key, state);
            if !menu.is_visible() {
                self.close_otto_menu();
            }
            return;
        }

        // Forward to open app menu
        if let Some(ref mut open) = self.open_app_menu {
            open.menu.handle_key(key, state);
            if !open.menu.is_visible() {
                self.close_app_menu();
            }
        }
    }

    fn on_keyboard_leave(&mut self, _ctx: &AppContext, surface: &wl_surface::WlSurface) {
        // Only close menus when focus leaves one of our layer surfaces.
        // Submenu popups are created without a keyboard grab, so they never
        // steal focus and this callback only fires when the user truly
        // leaves the topbar (e.g. clicks on another window).
        let is_our_layer = self
            .right_surface
            .as_ref()
            .map(|s| s.wl_surface() == *surface)
            .unwrap_or(false)
            || self
                .left_surface
                .as_ref()
                .map(|s| s.wl_surface() == *surface)
                .unwrap_or(false);

        if !is_our_layer {
            return;
        }

        if self.open_menu.is_some() {
            self.close_menu();
        }
        if self.open_app_menu.is_some() {
            self.close_app_menu();
        }
        if self.open_power_menu.is_some() {
            self.close_power_menu();
        }
        if self.open_layout_menu.is_some() {
            self.close_layout_menu();
        }
        if self.open_notifications_menu.is_some() {
            self.close_notifications_menu();
        }
        if self.open_network_menu.is_some() {
            self.close_network_menu();
        }
        if self.open_sound_menu.is_some() {
            self.close_sound_menu();
        }
        if self.open_otto_menu.is_some() {
            self.close_otto_menu();
        }
    }

    /// The bar, described. Which panel is asked for decides what is in it:
    /// the menus on the left, the tray and the clock on the right.
    fn accessibility(&mut self, _ctx: &AppContext, surface: &ObjectId) -> Option<A11yTree> {
        if let Some(dialog) = self
            .join_dialog
            .as_ref()
            .filter(|d| d.surface_id().as_ref() == Some(surface))
        {
            return Some(dialog.accessibility());
        }
        let left = self
            .left_surface
            .as_ref()
            .map(|s| s.wl_surface().id() == *surface)
            .unwrap_or(false);

        if left {
            let height = self.left.height;
            let active = self.left.menu_state.active_index();
            let items: Vec<(usize, String, f32, f32)> = self
                .left
                .menu_item_rects()
                .into_iter()
                .enumerate()
                .filter_map(|(index, (x, width))| {
                    let label = self.left.menu_state.items().get(index)?.label.clone()?;
                    Some((index, label, x, width))
                })
                .collect();

            let mut tree = A11yTree::new(otto_kit::t!("a11y-menu-bar"));
            tree.region(
                MENUS,
                Rect::from_xywh(0.0, 0.0, self.left.width, height),
                Role::MenuBar,
                otto_kit::t!("a11y-menu-bar"),
                |tree| {
                    let (x, y, w, h) = self.left.logo_rect();
                    tree.control(
                        OTTO_MENU,
                        Rect::from_xywh(x, y, w, h),
                        Role::MenuItem,
                        true,
                        |node| {
                            node.set_label(otto_kit::t!("bar-otto-menu"));
                            node.set_expanded(
                                self.open_otto_menu.is_some() && !self.app_name_menu_open,
                            );
                            node.set_has_popup(otto_kit::accessibility::HasPopup::Menu);
                            node.add_action(Action::Click);
                        },
                    );
                    for (index, label, x, width) in items {
                        let bounds = Rect::from_xywh(x, 0.0, width, height);
                        tree.control(menu_focus(index), bounds, Role::MenuItem, true, |node| {
                            node.set_label(label);
                            // The open menu is the expanded one; the rest are
                            // menus that could be opened.
                            node.set_expanded(active == Some(index));
                            node.set_has_popup(otto_kit::accessibility::HasPopup::Menu);
                            node.add_action(Action::Click);
                        });
                    }
                },
            );
            return Some(tree);
        }

        let height = self.right.height;
        let mut tree = A11yTree::new(otto_kit::t!("a11y-status"));

        // A tray icon carries no label of its own — it is an icon. Its tooltip
        // is what the application calls it, and failing that the service name
        // it registered under: either beats "tray item 3", which tells a
        // screen reader user only that something is there.
        let tray = crate::tray::current_items();

        for (index, item) in self.right.tray_menu_state.items().iter().enumerate() {
            let Some((x, y, w, h)) = self.right.tray_item_rect(index) else {
                continue;
            };
            let label = item
                .label
                .clone()
                .or_else(|| tray.get(index).and_then(|t| t.tooltip.clone()))
                .or_else(|| tray.get(index).map(tray_name))
                .unwrap_or_else(|| {
                    otto_kit::t_owned!("a11y-tray-item", number = index as f64 + 1.0)
                });
            tree.control(
                tray_focus(index),
                Rect::from_xywh(x, y, w, h),
                Role::Button,
                true,
                |node| {
                    node.set_label(label);
                    node.add_action(Action::Click);
                },
            );
        }

        // The battery is a button, because clicking it opens a menu — and it
        // reads as a percentage, not as a picture of a battery.
        if let Some((x, y, w, h)) = self.right.battery_rect() {
            let label = battery_label();
            tree.control(
                BATTERY,
                Rect::from_xywh(x, y, w, h),
                Role::Button,
                true,
                |node| {
                    node.set_label(label);
                    node.set_has_popup(otto_kit::accessibility::HasPopup::Menu);
                    node.add_action(Action::Click);
                    // Announced as it changes, like the clock: a battery
                    // reaching 10% is worth hearing without asking.
                    node.set_live(otto_kit::accessibility::Live::Polite);
                },
            );
        }

        // The network indicator reads as its state in words, and is
        // announced when it changes: a dropped connection is worth hearing.
        if let Some((x, y, w, h)) = self.right.network_rect() {
            let label = crate::network::label();
            tree.control(
                NETWORK,
                Rect::from_xywh(x, y, w, h),
                Role::Button,
                true,
                |node| {
                    node.set_label(label);
                    node.set_expanded(self.open_network_menu.is_some());
                    node.set_has_popup(otto_kit::accessibility::HasPopup::Menu);
                    node.add_action(Action::Click);
                    node.set_live(otto_kit::accessibility::Live::Polite);
                },
            );
        }

        // The sound indicator reads as the output, its volume and whether it
        // is muted, and is announced as that changes.
        if let Some((x, y, w, h)) = self.right.sound_rect() {
            let label = crate::sound::label();
            tree.control(
                SOUND,
                Rect::from_xywh(x, y, w, h),
                Role::Button,
                true,
                |node| {
                    node.set_label(label);
                    node.set_expanded(self.open_sound_menu.is_some());
                    node.set_has_popup(otto_kit::accessibility::HasPopup::Menu);
                    node.add_action(Action::Click);
                    node.set_live(otto_kit::accessibility::Live::Polite);
                },
            );
        }

        // The bell reads as whether Do Not Disturb is on.
        if let Some((x, y, w, h)) = self.right.notifications_rect() {
            tree.control(
                NOTIFICATIONS,
                Rect::from_xywh(x, y, w, h),
                Role::Button,
                true,
                |node| {
                    node.set_label(crate::notifications::label());
                    node.set_expanded(self.open_notifications_menu.is_some());
                    node.set_has_popup(otto_kit::accessibility::HasPopup::Menu);
                    node.add_action(Action::Click);
                    node.set_live(otto_kit::accessibility::Live::Polite);
                },
            );
        }

        // The layout indicator reads as the layout's name, not its code, and
        // is announced when it changes: a switch from a key combination is
        // otherwise silent.
        if let Some((x, y, w, h)) = self.right.keyboard_rect() {
            let name = crate::keyboard_layout::layouts()
                .map(|l| l.active_name())
                .unwrap_or_default();
            tree.control(
                KEYBOARD_LAYOUT,
                Rect::from_xywh(x, y, w, h),
                Role::Button,
                true,
                |node| {
                    node.set_label(otto_kit::t_owned!(
                        "bar-keyboard-layout-label",
                        layout = name
                    ));
                    node.set_has_popup(otto_kit::accessibility::HasPopup::Menu);
                    node.add_action(Action::Click);
                    node.set_live(otto_kit::accessibility::Live::Polite);
                },
            );
        }

        // The clock reads as what it says, and is announced when it changes:
        // it is the one thing on the bar that moves on its own. A hidden one
        // is not there to read.
        if !crate::clock::shown() {
            return Some(tree);
        }
        let clock = Rect::from_xywh(
            self.right.width - self.right.clock_width(),
            0.0,
            self.right.clock_width(),
            height,
        );
        let time = self.right.clock.text.clone();
        tree.control(CLOCK, clock, Role::Label, false, |node| {
            // The time goes in `value`, which is where AT-SPI looks for a
            // label's text; the live region is what makes a change announce
            // itself rather than waiting to be asked.
            node.set_value(time);
            node.set_live(otto_kit::accessibility::Live::Polite);
        });

        Some(tree)
    }

    /// A screen reader acted on the bar or the password dialog. On the bar a
    /// click opens that menu or activates that tray item, exactly as a
    /// pointer click does; the dialog takes every action it advertises.
    fn on_accessibility_action(
        &mut self,
        _ctx: &AppContext,
        surface: &ObjectId,
        request: &ActionRequest,
    ) {
        let on_dialog = self
            .join_dialog
            .as_ref()
            .is_some_and(|d| d.surface_id().as_ref() == Some(surface));
        if on_dialog {
            let outcome = self
                .join_dialog
                .as_mut()
                .and_then(|d| d.on_accessibility_action(request));
            if let Some(outcome) = outcome {
                self.finish_join_dialog(outcome);
            }
            return;
        }
        if !matches!(request.action, Action::Click) {
            return;
        }
        let node = request.target_node;

        let left = self
            .left_surface
            .as_ref()
            .map(|s| s.wl_surface().id() == *surface)
            .unwrap_or(false);

        if left {
            if node == otto_kit::accessibility::node_id(OTTO_MENU) {
                self.toggle_otto_menu(false);
                return;
            }
            let count = self.left.menu_state.items().len();
            if let Some(index) =
                (0..count).find(|i| otto_kit::accessibility::node_id(menu_focus(*i)) == node)
            {
                self.open_menu_at(index);
            }
            return;
        }

        if node == otto_kit::accessibility::node_id(NETWORK) {
            self.toggle_network_menu();
            return;
        }

        if node == otto_kit::accessibility::node_id(SOUND) {
            self.toggle_sound_menu();
            return;
        }

        if node == otto_kit::accessibility::node_id(NOTIFICATIONS) {
            self.toggle_notifications_menu();
            return;
        }

        if node == otto_kit::accessibility::node_id(KEYBOARD_LAYOUT) {
            let was_open = self.open_layout_menu.is_some();
            self.close_layout_menu();
            if !was_open {
                self.show_layout_menu();
            }
            return;
        }

        let count = self.right.tray_menu_state.items().len();
        if let Some(index) =
            (0..count).find(|i| otto_kit::accessibility::node_id(tray_focus(*i)) == node)
        {
            // Where the icon is, since an SNI menu opens at the pointer.
            let (x, y) = self
                .right
                .tray_item_rect(index)
                .map(|(x, y, w, h)| (x + w / 2.0, y + h))
                .unwrap_or((0.0, self.right.height));
            crate::tray::activate_item(index, x as i32, y as i32);
        }
    }

    fn on_update(&mut self, _ctx: &AppContext) {
        let mut dirty = false;

        // Detect menus closed externally (e.g. popup_done from click-outside)
        let menu_gone = self
            .open_menu
            .as_ref()
            .is_some_and(|m| !m.menu.is_visible());
        if menu_gone {
            self.close_menu();
            dirty = true;
        }
        let app_menu_gone = self
            .open_app_menu
            .as_ref()
            .is_some_and(|m| !m.menu.is_visible());
        if app_menu_gone {
            self.close_app_menu();
            dirty = true;
        }
        let power_menu_gone = self
            .open_power_menu
            .as_ref()
            .is_some_and(|m| !m.menu.is_visible());
        if power_menu_gone {
            self.close_power_menu();
            dirty = true;
        }
        let layout_menu_gone = self
            .open_layout_menu
            .as_ref()
            .is_some_and(|m| !m.is_visible());
        if layout_menu_gone {
            self.close_layout_menu();
            dirty = true;
        }
        let notifications_menu_gone = self
            .open_notifications_menu
            .as_ref()
            .is_some_and(|m| !m.is_visible());
        if notifications_menu_gone {
            self.close_notifications_menu();
            dirty = true;
        }
        let network_menu_gone = self
            .open_network_menu
            .as_ref()
            .is_some_and(|m| !m.is_visible());
        if network_menu_gone {
            self.close_network_menu();
            dirty = true;
        }
        let sound_menu_gone = self
            .open_sound_menu
            .as_ref()
            .is_some_and(|m| !m.is_visible());
        if sound_menu_gone {
            self.close_sound_menu();
            dirty = true;
        }
        let otto_menu_gone = self
            .open_otto_menu
            .as_ref()
            .is_some_and(|m| !m.is_visible());
        if otto_menu_gone {
            self.close_otto_menu();
        }

        // Do Not Disturb or the bell's setting changed.
        let notifications_gen = crate::notifications::generation();
        if notifications_gen != self.last_notifications_gen {
            self.last_notifications_gen = notifications_gen;
            self.refresh_notifications_menu();
            dirty = true;
        }

        // A layout switch, or the layouts or the setting changed.
        let layout_gen = crate::keyboard_layout::generation();
        if layout_gen != self.last_layout_gen {
            self.last_layout_gen = layout_gen;
            self.refresh_layout_menu();
            dirty = true;
        }

        // A password to ask for: the menu's, or NetworkManager's.
        if self.join_dialog.is_none() {
            if let Some(purpose) = crate::network::take_dialog_request() {
                self.open_join_dialog(purpose);
            } else if let Some(ask) = crate::secret_agent::take_ask() {
                self.open_join_dialog(crate::join_dialog::Purpose::Agent {
                    cancelled: ask.cancelled,
                    request: ask.request,
                    retry: ask.retry,
                    reply: ask.reply,
                });
            }
        }
        // NetworkManager withdrew the question on screen.
        let withdrawn = self.join_dialog.as_ref().is_some_and(|d| d.withdrawn());
        if withdrawn {
            if let Some(mut dialog) = self.join_dialog.take() {
                let outcome = dialog.finish(false);
                self.finish_join_dialog(outcome);
            }
        }

        // The network menu is open: scan again once the last one is old,
        // and as soon as Other Networks opens.
        if let Some(menu) = self.open_network_menu.as_ref() {
            let submenu_open = menu.state().borrow().has_open_submenu_at(0);
            if submenu_open && !self.network_submenu_was_open {
                crate::network::scan_now();
            } else {
                crate::network::scan_soon();
            }
            self.network_submenu_was_open = submenu_open;
        } else {
            self.network_submenu_was_open = false;
        }

        // NetworkManager changed something, or the setting moved.
        let network_gen = crate::network::generation();
        if network_gen != self.last_network_gen {
            self.last_network_gen = network_gen;
            self.refresh_network_menu();
            dirty = true;
        }
        // A volume, a default or an app playing changed, or the setting.
        let sound_gen = crate::sound::generation();
        if sound_gen != self.last_sound_gen {
            self.last_sound_gen = sound_gen;
            self.refresh_sound_menu();
            dirty = true;
        }

        // The connecting animation moved on a step.
        if crate::network::step_changed() {
            self.redraw_right();
        }

        // Check if clock text changed
        if self.right.clock.tick() {
            dirty = true;
        }

        // The battery moved, or the cable went in or out.
        let power_gen = crate::power::generation();
        if power_gen != self.last_power_gen {
            self.last_power_gen = power_gen;
            self.refresh_power_menu();
            dirty = true;
        }

        // A tray item refetched its menu because the applet changed it.
        let menu_gen = crate::tray::menu_generation();
        if menu_gen != self.last_menu_gen {
            self.last_menu_gen = menu_gen;
            // Several may have landed since the last wake; only the newest
            // for the open menu matters.
            let latest = crate::tray::take_pending_refreshes()
                .into_iter()
                .rev()
                .find(|r| {
                    self.open_menu
                        .as_ref()
                        .is_some_and(|o| o.service == r.service && o.item_path == r.item_path)
                });
            if let Some(pending) = latest {
                self.refresh_tray_menu(pending);
            }
        }

        // Check if tray items changed (also bumped when pending menu arrives)
        let gen = crate::tray::generation();
        if gen != self.last_tray_gen {
            self.last_tray_gen = gen;
            self.right.sync_tray_items();
            dirty = true;

            // Check for a pending context menu to display
            if let Some(pending) = crate::tray::take_pending_menu() {
                // Find which tray index this menu belongs to using service + object path
                let items = crate::tray::current_items();
                let tray_index = items
                    .iter()
                    .position(|t| t.service == pending.service && t.path == pending.item_path);

                if let Some(tray_index) = tray_index {
                    self.pending_menu_index = None;
                    // Close any existing menu first
                    self.close_menu();
                    // Keep active highlight for the menu owner
                    self.right.tray_menu_state.set_active(Some(tray_index));
                    // Use stored input serial for popup keyboard grab
                    self.show_pending_menu(pending, tray_index);
                } else {
                    tracing::warn!(
                        "pending tray menu for unknown item (service: {}, path: {})",
                        pending.service,
                        pending.item_path,
                    );
                }
            }
        }

        // The compositor's preferred scale can arrive after the panels were
        // first sized, and a size that could not be set yet (no surface style)
        // is still owed, so either is redone here. Only once there is a style
        // to set it on: without one this would redraw every pass.
        if has_surface_style(&self.right_surface)
            && style_size_stale(self.right_style_size, self.last_right_width)
        {
            dirty = true;
        }
        if dirty {
            self.update_right_panel(true);
        }
        if has_surface_style(&self.left_surface)
            && style_size_stale(self.left_style_size, self.last_left_width)
        {
            self.update_left_panel(true);
        }

        // Check if focused app changed
        let focus_gen = otto_kit::utils::focus_watcher::generation();
        if focus_gen != self.last_focus_gen {
            self.last_focus_gen = focus_gen;
            let focused = otto_kit::utils::focus_watcher::current_focused_app();
            let name = otto_kit::desktop_entry::display_name_for_app(&focused.app_id);
            // Close any open app menu when focus changes
            self.close_app_menu();
            self.left.set_app_name(&name);
            self.update_left_panel(true);
            // The menu itself follows focus on org.otto.Shell1 (appmenu.rs).
        }

        // Check if app menu was fetched
        let appmenu_gen = crate::appmenu::generation();
        if appmenu_gen != self.last_appmenu_gen {
            self.last_appmenu_gen = appmenu_gen;

            // Check for a pending submenu popup
            if let Some(pending) = crate::appmenu::take_pending_submenu() {
                self.pending_app_menu_index = None;
                self.close_app_menu();
                // item_index is 0-based among visible menu items;
                // in the left panel, index 0 = app name, so menu item N is at N+1
                self.left
                    .menu_state
                    .set_active(Some(pending.item_index + 1));
                self.show_app_submenu(pending);
                // close_app_menu drew the bar with nothing active; draw the
                // open title's highlight.
                self.redraw_left();
            } else {
                // Menu layout itself changed — update left panel items
                let menu = crate::appmenu::current_menu();
                let address = menu
                    .as_ref()
                    .map(|m| (m.service.clone(), m.menu_path.clone()));
                if address.is_none() || address != self.app_menu_address {
                    // Gone, turned off in Settings, or another app's menu
                    // (focus can move through two windows between frames):
                    // nothing of the old one stays open, and a submenu still
                    // being fetched for it is dropped (appmenu.rs) rather
                    // than left pending under a highlighted title.
                    self.close_app_menu();
                }
                self.app_menu_address = address;
                self.left.set_app_menu(menu.as_ref());
                self.update_left_panel(true);
            }
        }

        // Clear active highlight if no menu is open and none is pending
        if self.open_menu.is_none()
            && self.pending_menu_index.is_none()
            && self.right.tray_menu_state.active_index().is_some()
        {
            self.right.tray_menu_state.set_active(None);
            self.redraw_right();
        }

        // Clear left panel active highlight if no app menu popup is open
        if self.open_app_menu.is_none()
            && self.pending_app_menu_index.is_none()
            && !self.app_name_menu_open
            && self.left.menu_state.active_index().is_some()
        {
            self.left.menu_state.set_active(None);
            self.redraw_left();
        }
    }

    fn idle_timeout(&self) -> Option<std::time::Duration> {
        // Wake when the clock text next changes (minute boundary for the
        // default format, second boundary when the format shows seconds).
        // Everything else (tray, focus, app menus) wakes the loop via
        // request_wakeup or Wayland events.
        let clock = crate::clock::Clock::until_next_change();
        // The connecting animation steps faster than any clock.
        let wake = match crate::network::until_next_step() {
            Some(step) => step.min(clock),
            None => clock,
        };
        // An open network menu scans on a beat, so the list stays current.
        Some(match self.open_network_menu {
            Some(_) => wake.min(crate::network::until_next_scan()),
            None => wake,
        })
    }

    fn on_key_event(
        &mut self,
        _ctx: &AppContext,
        event: &KeyEvent,
        state: wl_keyboard::KeyState,
        _serial: u32,
    ) {
        if state != wl_keyboard::KeyState::Pressed {
            return;
        }
        let Some(dialog) = self.join_dialog.as_mut() else {
            return;
        };
        if let Some(outcome) = dialog.on_key(event) {
            self.finish_join_dialog(outcome);
        }
    }

    fn on_pointer_event(&mut self, _ctx: &AppContext, events: &[PointerEvent]) {
        let right_wl = self.right_surface.as_ref().map(|s| s.wl_surface().clone());
        let left_wl = self.left_surface.as_ref().map(|s| s.wl_surface().clone());

        for event in events {
            if let Some(dialog) = self.join_dialog.as_mut() {
                if dialog.is_surface(&event.surface) {
                    let (x, y) = (event.position.0 as f32, event.position.1 as f32);
                    match event.kind {
                        PointerEventKind::Press { button: 0x110, .. } => dialog.press(x, y),
                        PointerEventKind::Release { button: 0x110, .. } => {
                            if let Some(outcome) = dialog.release(x, y) {
                                self.finish_join_dialog(outcome);
                            }
                        }
                        _ => {}
                    }
                    continue;
                }
            }
            let on_right = right_wl
                .as_ref()
                .map(|w| event.surface == *w)
                .unwrap_or(false);
            let on_left = left_wl
                .as_ref()
                .map(|w| event.surface == *w)
                .unwrap_or(false);

            if on_left && matches!(event.kind, PointerEventKind::Motion { .. }) {
                self.handle_left_motion(event.position.0 as f32);
            }
            if let PointerEventKind::Axis { vertical, .. } = event.kind {
                if on_right && self.right.sound_at(event.position.0 as f32) {
                    crate::sound::scroll(vertical.value120, vertical.absolute);
                }
            }
            if let PointerEventKind::Press { button, .. } = event.kind {
                if on_right {
                    match button {
                        0x110 => self.handle_right_click(event), // BTN_LEFT → context menu
                        0x111 => self.handle_right_left_click(event), // BTN_RIGHT → SNI Activate
                        0x112 => self.handle_right_middle_click(event), // BTN_MIDDLE
                        _ => {}
                    }
                } else if on_left {
                    self.handle_left_click(event);
                }
            }
        }
    }
}

/// Whether a panel has a surface style its size can be set on.
fn has_surface_style(surface: &Option<LayerShellSurface>) -> bool {
    AppContext::surface_style_manager().is_some()
        && surface
            .as_ref()
            .is_some_and(|surface| surface.base_surface().surface_style().is_some())
}

/// Whether a panel's surface-style size, last set for `applied` (width and
/// scale), needs setting again for `width` at the current fractional scale.
fn style_size_stale(applied: Option<(f32, f64)>, width: f32) -> bool {
    applied.is_none_or(|(w, scale)| {
        (width - w).abs() >= 1.0 || scale != AppContext::fractional_scale()
    })
}

/// The battery's state in words: the menu's first line and what a screen
/// reader calls the indicator.
fn battery_label() -> String {
    let battery = crate::power::battery();
    let percent = battery.percentage.round();
    match (
        battery.state,
        crate::power::format_duration(battery.seconds_left),
    ) {
        (crate::power::ChargeState::Charging, Some(time)) => {
            otto_kit::t_owned!("bar-battery-charging-time", percent = percent, time = time)
        }
        (crate::power::ChargeState::Discharging, Some(time)) => {
            otto_kit::t_owned!("bar-battery-remaining", percent = percent, time = time)
        }
        (crate::power::ChargeState::Full, _) => {
            otto_kit::t_owned!("bar-battery-full", percent = percent)
        }
        // Charging, but UPower has not worked out how long for yet: say it is
        // charging rather than show a bare percentage, which reads as on
        // battery.
        (crate::power::ChargeState::Charging, None) => {
            otto_kit::t_owned!("bar-battery-charging", percent = percent)
        }
        (crate::power::ChargeState::Plugged, _) => {
            otto_kit::t_owned!("bar-battery-plugged", percent = percent)
        }
        // No estimate yet on battery: UPower reports zero for a while after
        // the cable moves, and an empty "— remaining" reads as a bug.
        _ => otto_kit::t_owned!("bar-battery-percent", percent = percent),
    }
}

/// The battery menu's items. `cpu` is passed in rather than read here so a
/// refresh can keep the frequencies the menu opened with.
fn power_menu_items(cpu: &crate::power::Cpu) -> Vec<KitMenuItem> {
    let cfg = battery_config();
    let mut items: Vec<KitMenuItem> = Vec::new();

    if cfg.show_battery_info {
        items.push(KitMenuItem::action(battery_label()).disabled());
    }

    if cfg.show_cpu_info {
        if cpu.cores > 0 {
            items.push(
                KitMenuItem::action(otto_kit::t_owned!(
                    "bar-cpu-frequency",
                    avg = crate::power::format_ghz(cpu.avg_ghz),
                    max = crate::power::format_ghz(cpu.max_ghz)
                ))
                .disabled(),
            );
        }
        if let Some(governor) = cpu.governor.as_deref() {
            items.push(
                KitMenuItem::action(otto_kit::t_owned!(
                    "bar-cpu-governor",
                    governor = governor.to_string()
                ))
                .disabled(),
            );
        }
    }

    let profiles = crate::power::profiles();
    if !profiles.entries.is_empty() {
        if !items.is_empty() {
            items.push(KitMenuItem::separator());
        }
        let selectable = profiles.backend != crate::power::Backend::ReadOnly;
        for profile in &profiles.entries {
            let mut item = KitMenuItem::action(&profile.label)
                .with_action_id(format!("profile:{}", profile.id));
            if profile.active {
                // The check column is how a menu says "this one", and it
                // keeps the labels aligned whether or not one is ticked.
                item = item.with_icon(MenuItemIcon::Named("object-select-symbolic".into()));
            }
            if !selectable {
                // Nothing on this machine can switch — power-profiles-daemon
                // is absent or masked, and no commands are configured. The
                // list still says what the CPU is set to.
                item = item.disabled();
            }
            items.push(item);
        }
    }

    if !cfg.settings_command.is_empty() {
        if !items.is_empty() {
            items.push(KitMenuItem::separator());
        }
        items.push(
            KitMenuItem::action(otto_kit::t!("bar-power-settings"))
                .with_action_id("settings".to_string()),
        );
    }

    items
}

/// Launch the settings app (`battery.settings_command`) with `extra` after
/// its own arguments, through [`spawn_detached`].
fn open_settings(extra: &[&str]) {
    let cfg = battery_config();
    let Some((program, args)) = cfg.settings_command.split_first() else {
        return;
    };
    let args: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .chain(extra.iter().copied())
        .collect();
    spawn_detached(program, &args);
}

/// Run `program` with `args`, detached into its own process group with no
/// stdio, and reaped on a thread so a launch leaves no zombie behind.
fn spawn_detached(program: &str, args: &[&str]) {
    use std::os::unix::process::CommandExt;
    let spawned = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .process_group(0)
        .spawn();
    match spawned {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(e) => tracing::warn!("{program}: {e}"),
    }
}

/// The Otto menu's items. About and Settings both open the settings app,
/// so they go only where it is configured; the way out (sleep, restart,
/// shut down, log out) is always there. A newer release, when there is one,
/// goes first.
fn otto_menu_items() -> Vec<KitMenuItem> {
    let mut items = Vec::new();
    if crate::update::available().is_some() {
        items.push(
            KitMenuItem::action(otto_kit::t!("bar-otto-update-available"))
                .with_action_id("update".to_string()),
        );
        items.push(KitMenuItem::separator());
    }
    if !battery_config().settings_command.is_empty() {
        items.push(
            KitMenuItem::action(otto_kit::t!("bar-otto-about")).with_action_id("about".to_string()),
        );
        items.push(KitMenuItem::separator());
        items.push(
            KitMenuItem::action(otto_kit::t!("bar-otto-settings"))
                .with_action_id("settings".to_string()),
        );
        items.push(KitMenuItem::separator());
    }
    items.push(sleep_item(sleep()));
    items.push(
        KitMenuItem::action(otto_kit::t!("bar-otto-restart")).with_action_id("restart".to_string()),
    );
    items.push(
        KitMenuItem::action(otto_kit::t!("bar-otto-shut-down"))
            .with_action_id("shutdown".to_string()),
    );
    items.push(KitMenuItem::separator());
    items.push(
        KitMenuItem::action(otto_kit::t!("bar-otto-lock"))
            .with_shortcut(otto_kit::t!("bar-otto-lock-shortcut"))
            .with_action_id("lock".to_string()),
    );
    items.push(
        KitMenuItem::action(otto_kit::t!("bar-otto-log-out")).with_action_id("logout".to_string()),
    );
    items
}

/// Which way the Otto menu sleeps. Whether the machine can hibernate is
/// asked of logind off the draw thread, once, at the first menu; until it
/// has answered, sleeping is a suspend. After that the preference is read
/// again at each menu, so a change in Settings shows at the next one.
fn sleep() -> otto_kit::power::Sleep {
    use otto_kit::power::Sleep;
    static ASKED: LazyLock<Arc<OnceLock<Sleep>>> = LazyLock::new(Sleep::current_in_background);
    match ASKED.get() {
        Some(_) => Sleep::current(),
        None => Sleep::SUSPEND,
    }
}

/// The sleep item: the preferred sleep, with the other one swapped in
/// while Cmd is held where the machine can hibernate. A suspend and a
/// suspend-then-hibernate are both "Sleep".
fn sleep_item(sleep: otto_kit::power::Sleep) -> KitMenuItem {
    let item = |action: PowerAction| {
        let label = match action {
            PowerAction::Hibernate => otto_kit::t!("bar-otto-hibernate"),
            _ => otto_kit::t!("bar-otto-sleep"),
        };
        KitMenuItem::action(label).with_action_id(action.name().to_string())
    };
    let preferred = item(sleep.preferred);
    match sleep.alternative {
        Some(alternative) => preferred.with_alternate(item(alternative)),
        None => preferred,
    }
}

/// The menu under the application's name: what Otto does with the focused
/// window and its application, whatever the application exports.
fn app_name_menu_items(app_name: &str) -> Vec<KitMenuItem> {
    vec![
        KitMenuItem::action(otto_kit::t!("bar-app-minimize"))
            .with_action_id("minimize".to_string()),
        KitMenuItem::separator(),
        KitMenuItem::action(otto_kit::t_owned!(
            "bar-app-quit",
            app = app_name.to_string()
        ))
        .with_action_id("quit".to_string()),
    ]
}

/// The least width of the network menu, in points: room for a network's
/// name and its note, so the usual list fits without the menu widening as
/// it fills in.
const NETWORK_MENU_MIN_WIDTH: f32 = 260.0;

/// How wide the network menu wants to be for `items`.
fn network_menu_width(
    items: &[KitMenuItem],
    style: &otto_kit::components::context_menu::ContextMenuStyle,
) -> f32 {
    otto_kit::components::context_menu::ContextMenuRenderer::compute_optimal_width(items, style)
        .max(NETWORK_MENU_MIN_WIDTH)
}

/// The network menu's items, from the snapshot as it is now.
fn network_menu_items() -> Vec<KitMenuItem> {
    crate::network::menu_items(
        &crate::network::snapshot(),
        !battery_config().settings_command.is_empty(),
    )
}

/// The keyboard layout menu's items: every layout by its full name, the
/// active one ticked, then the keyboard settings.
fn layout_menu_items(layouts: &crate::keyboard_layout::Layouts) -> Vec<KitMenuItem> {
    let mut items: Vec<KitMenuItem> = layouts
        .names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let item = KitMenuItem::action(name).with_action_id(format!("layout:{index}"));
            if index == layouts.active {
                // The check column, as the power profiles use it.
                item.with_icon(MenuItemIcon::Named("object-select-symbolic".into()))
            } else {
                item
            }
        })
        .collect();
    if !battery_config().settings_command.is_empty() {
        items.push(KitMenuItem::separator());
        items.push(
            KitMenuItem::action(otto_kit::t!("bar-keyboard-settings"))
                .with_action_id("settings".to_string()),
        );
    }
    items
}

/// Build a map from dbusmenu item id → label (raw, with mnemonics).
/// Used to resolve stale IDs when activating items.
fn build_id_label_map(items: &[crate::dbusmenu::MenuItem]) -> HashMap<i32, String> {
    let mut map = HashMap::new();
    collect_id_labels(items, &mut map);
    map
}

fn collect_id_labels(items: &[crate::dbusmenu::MenuItem], map: &mut HashMap<i32, String>) {
    for item in items {
        if !item.label.is_empty() {
            map.insert(item.id, item.label.clone());
        }
        collect_id_labels(&item.children, map);
    }
}
fn convert_dbusmenu_items(items: &[crate::dbusmenu::MenuItem]) -> Vec<KitMenuItem> {
    // A menu with a toggle in it keeps every label in line with the toggle's.
    let gutter = items
        .iter()
        .any(|item| item.visible && item.checked.is_some());
    items
        .iter()
        .filter(|item| item.visible)
        .map(|item| {
            if item.item_type == crate::dbusmenu::MenuItemType::Separator {
                return KitMenuItem::separator();
            }

            let label = item.label.replace('_', ""); // strip mnemonics

            // Resolve icon: prefer named XDG icon; fall back to raw pixmap
            let icon = item
                .icon_name
                .as_deref()
                .filter(|n| !n.is_empty())
                .map(|n| MenuItemIcon::Named(n.to_string()))
                .or_else(|| {
                    item.icon_data
                        .as_ref()
                        .map(|(w, h, data)| MenuItemIcon::Pixmap {
                            data: data.clone(),
                            width: *w,
                            height: *h,
                        })
                });

            if !item.children.is_empty() {
                let children = convert_dbusmenu_items(&item.children);
                let mut kit = KitMenuItem::submenu(label, children);
                if let Some(icon) = icon {
                    kit = kit.with_icon(icon);
                }
                if !item.enabled {
                    kit = kit.disabled();
                }
                kit
            } else {
                let mut kit = KitMenuItem::action(&label).with_action_id(item.id.to_string());
                if let Some(shortcut) = &item.shortcut {
                    kit = kit.with_shortcut(shortcut.clone());
                }
                match item.checked {
                    Some(checked) => kit = kit.with_checked(checked),
                    None if gutter => kit = kit.with_check_gutter(),
                    None => {}
                }
                if let Some(icon) = icon {
                    kit = kit.with_icon(icon);
                }
                if !item.enabled {
                    kit = kit.disabled();
                }
                kit
            }
        })
        .collect()
}
