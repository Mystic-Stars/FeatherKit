//! Global actions and default keyboard shortcuts.

use cpui::Keymap;

cpui::actions! {
    /// Application-wide commands bound to keyboard shortcuts and buttons.
    pub enum Command {
        FocusSearch = "focus-search",
        OpenSettings = "open-settings",
        GoHome = "go-home",
        CopyOutput = "copy-output",
        SmartPaste = "smart-paste",
        ToggleOnTop = "toggle-on-top",
        ToggleSidebar = "toggle-sidebar",
        CloseTab = "close-tab",
        ReopenTab = "reopen-tab",
        NextTab = "next-tab",
        PrevTab = "prev-tab",
        Tab1 = "tab-1",
        Tab2 = "tab-2",
        Tab3 = "tab-3",
        Tab4 = "tab-4",
        Tab5 = "tab-5",
        Tab6 = "tab-6",
        Tab7 = "tab-7",
        Tab8 = "tab-8",
        Tab9 = "tab-9",
    }
}

/// Builds the default cross-platform keymap (`mod` = Ctrl on Windows/Linux, Cmd on macOS).
pub fn default_keymap() -> Keymap {
    Keymap::new()
        .bind("mod-k", Command::FocusSearch)
        .bind("mod-,", Command::OpenSettings)
        .bind("alt-home", Command::GoHome)
        .bind("mod-shift-c", Command::CopyOutput)
        .bind("mod-shift-v", Command::SmartPaste)
        .bind("mod-shift-t", Command::ToggleOnTop)
        .bind("mod-b", Command::ToggleSidebar)
        .bind("mod-w", Command::CloseTab)
        .bind("mod-shift-r", Command::ReopenTab)
        .bind("ctrl-tab", Command::NextTab)
        .bind("ctrl-shift-tab", Command::PrevTab)
        .bind("mod-1", Command::Tab1)
        .bind("mod-2", Command::Tab2)
        .bind("mod-3", Command::Tab3)
        .bind("mod-4", Command::Tab4)
        .bind("mod-5", Command::Tab5)
        .bind("mod-6", Command::Tab6)
        .bind("mod-7", Command::Tab7)
        .bind("mod-8", Command::Tab8)
        .bind("mod-9", Command::Tab9)
}
