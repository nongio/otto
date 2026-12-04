#![allow(clippy::module_inception)]
mod data;
mod group;
mod renderer;
mod style;

pub use data::{
    MenuItem, MenuItemIcon, MenuItemKind, MenuPicture, MenuSlider, SliderChange, SliderPicker,
    SliderToggle, VisualState, HEADER_HEIGHT, PICTURE_PADDING, SLIDER_HEIGHT,
};
pub use group::MenuItemGroup;
pub use renderer::{
    slider_layout, slider_readout, MenuItemRenderer, SliderLayout, CHECK_GUTTER, PICKER_WIDTH,
    SWITCH_GAP, SWITCH_HEIGHT, SWITCH_WIDTH, TRAILING_CHECK,
};
pub use style::MenuItemStyle;

// Backward compatibility alias
pub use VisualState as MenuItemState;
