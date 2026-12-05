//! Global actions and default keyboard shortcuts.

use cpui::Keymap;

cpui::actions! {
    /// Application-wide commands bound to keyboard shortcuts and buttons.
    pub enum Command {
        FocusSearch = "focus-search",
        OpenSettings = "open-settings",
        GoHome = "go-home",
        CopyOutput = "copy-output",
        ToggleOnTop = "toggle-on-top",
        ToggleSidebar = "toggle-sidebar",
        CloseTab = "close-tab",
        NextTab = "next-tab",
        PrevTab = "prev-tab",
    }
}

/// Builds the default cross-platform keymap (`mod` = Ctrl on Windows/Linux, Cmd on macOS).
pub fn default_keymap() -> Keymap {
    Keymap::new()
        .bind("mod-k", Command::FocusSearch)
        .bind("mod-,", Command::OpenSettings)
        .bind("alt-home", Command::GoHome)
        .bind("mod-shift-c", Command::CopyOutput)
        .bind("mod-shift-t", Command::ToggleOnTop)
        .bind("mod-b", Command::ToggleSidebar)
        .bind("mod-w", Command::CloseTab)
        .bind("ctrl-tab", Command::NextTab)
        .bind("ctrl-shift-tab", Command::PrevTab)
}
