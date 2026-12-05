//! FeatherKit GUI crate (CPUI 0.1.3).

use cpui::{App, Ui};

/// Top-level FeatherKit application state.
#[derive(Default)]
pub struct FeatherKit;

impl FeatherKit {
    /// Creates an application instance suitable for offscreen tests.
    pub fn for_test() -> Self {
        Self
    }
}

impl App for FeatherKit {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().fill().center().gap(12).children(|ui| {
            ui.title("FeatherKit");
            ui.text("Lightweight developer toolkit").muted();
        });
    }
}
