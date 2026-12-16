//! The right-click menu of a chat log: Copy and Select All.
//!
//! The host owns the window and says where the press was; this builds the
//! menu, shows it as a popup of the host's surface and keeps what was picked
//! until the host's loop collects it with [`ChatMenu::take_picked`].

use std::cell::RefCell;
use std::rc::Rc;

use otto_kit::components::context_menu::{ContextMenu, ContextMenuStyle};
use otto_kit::components::menu_item::MenuItem;
use otto_kit::AppContext;
use smithay_client_toolkit::reexports::protocols::xdg::shell::client::{
    xdg_positioner as pos, xdg_surface::XdgSurface,
};
use smithay_client_toolkit::reexports::protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::ZwlrLayerSurfaceV1;
use smithay_client_toolkit::shell::xdg::XdgPositioner;

/// What a row of the menu asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatMenuPick {
    Copy,
    SelectAll,
}

/// The surface the menu hangs off.
pub enum MenuParent<'a> {
    Window(&'a XdgSurface),
    Layer(&'a ZwlrLayerSurfaceV1),
}

/// The menu, built once with the window (a menu cannot be built from inside
/// a pointer handler).
pub struct ChatMenu {
    menu: ContextMenu,
    picked: Rc<RefCell<Option<(ChatMenuPick, u32)>>>,
}

impl Default for ChatMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl ChatMenu {
    pub fn new() -> Self {
        Self {
            menu: ContextMenu::new(Vec::new()),
            picked: Rc::new(RefCell::new(None)),
        }
    }

    /// Whether it is on screen.
    pub fn is_open(&self) -> bool {
        self.menu.is_visible()
    }

    /// What was picked, with the serial of the press that opened the menu.
    pub fn take_picked(&self) -> Option<(ChatMenuPick, u32)> {
        self.picked.borrow_mut().take()
    }

    /// Open it at `at` (the parent surface's points) for the press `serial`.
    /// Copy is there to use when `has_text`.
    pub fn open(&self, parent: MenuParent, at: (f32, f32), serial: u32, has_text: bool) {
        let Ok(positioner) = XdgPositioner::new(AppContext::xdg_shell_state()) else {
            return;
        };
        let mut copy = MenuItem::action(otto_kit::t_owned!("studio-copy"))
            .with_action_id("copy")
            .with_shortcut("⌘C");
        if !has_text {
            copy = copy.disabled();
        }
        let select_all = MenuItem::action(otto_kit::t_owned!("studio-select-all"))
            .with_action_id("select_all")
            .with_shortcut("⌘A");
        self.menu
            .state()
            .borrow_mut()
            .set_items(vec![copy, select_all]);
        self.menu
            .clone()
            .with_style(ContextMenuStyle::default().with_theme(AppContext::current_theme()));
        let (width, height) = self.menu.get_size_at_depth(0);
        positioner.set_size(width as i32, height as i32);
        positioner.set_anchor_rect(at.0 as i32, at.1 as i32, 1, 1);
        positioner.set_anchor(pos::Anchor::TopLeft);
        positioner.set_gravity(pos::Gravity::BottomRight);
        positioner.set_constraint_adjustment(
            pos::ConstraintAdjustment::SlideX
                | pos::ConstraintAdjustment::SlideY
                | pos::ConstraintAdjustment::FlipX
                | pos::ConstraintAdjustment::FlipY,
        );
        let picked = Rc::clone(&self.picked);
        self.menu.clone().on_item_click(move |id| {
            let pick = match id {
                "copy" => ChatMenuPick::Copy,
                "select_all" => ChatMenuPick::SelectAll,
                _ => return,
            };
            *picked.borrow_mut() = Some((pick, serial));
            AppContext::request_wakeup();
        });
        match parent {
            MenuParent::Window(xdg) => self.menu.show(xdg, &positioner, serial),
            MenuParent::Layer(layer) => {
                self.menu
                    .show_for_layer_with_grab(layer, &positioner, serial)
            }
        }
    }
}
