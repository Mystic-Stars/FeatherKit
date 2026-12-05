//! Reusable composite widgets built strictly from native CPUI primitives.

pub mod accent_picker;
pub mod copy;
pub mod io_panel;
pub mod job;
pub mod option_row;
pub mod page;
pub mod tool_card;

pub use accent_picker::accent_picker;
pub use copy::{copy_button, copy_icon_button, value_row, value_row_with_badge};
pub use io_panel::{
    IoEvents, IoSpec, fill_rows, input_panel, io_split, mono_view, output_panel, status_badges,
};
pub use job::{Job, ProgressJob};
pub use option_row::option_row;
pub use page::{format_byte_size, section};
pub use tool_card::tool_card;
