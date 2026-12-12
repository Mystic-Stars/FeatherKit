//! Native window chrome controller supporting runtime frameless <-> system frame toggling.
//!
//! On Windows, hooks the application's own top-level `HWND` with a lightweight Win32 subclass
//! (`WM_NCCALCSIZE` + `WM_NCHITTEST` + `WM_NCACTIVATE`) so frameless mode preserves native
//! Windows 11 rounded corners, drop shadows, Aero Snap, and 8-direction border resizing while
//! letting CPUI render the entire custom title bar using native widgets.

/// Returns whether custom frameless window chrome is supported on this platform.
pub const fn supports_frameless() -> bool {
    cfg!(any(target_os = "windows", target_os = "macos"))
}

/// Returns whether the platform needs custom minimize/maximize/close buttons in the title bar.
///
/// On Windows we draw the three caption buttons with CPUI; on macOS the system traffic lights
/// remain visible via `Options::integrated_title_bar`.
pub const fn needs_window_buttons() -> bool {
    cfg!(target_os = "windows")
}

#[cfg(target_os = "windows")]
mod imp {
    use std::ffi::c_void;

    use cpui::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmExtendFrameIntoClientArea,
        DwmSetWindowAttribute,
    };
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
    };
    use windows_sys::Win32::UI::Controls::MARGINS;
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, GetWindowRect, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTLEFT, HTRIGHT,
        HTTOP, HTTOPLEFT, HTTOPRIGHT, IsZoomed, NCCALCSIZE_PARAMS, SM_CXFRAME, SM_CXPADDEDBORDER,
        SM_CYFRAME, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
        SetWindowPos, WM_NCACTIVATE, WM_NCCALCSIZE, WM_NCDESTROY, WM_NCHITTEST,
    };

    const SUBCLASS_ID: usize = 0xFE47_0001;

    unsafe extern "system" fn subclass_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _uid: usize,
        _ref_data: usize,
    ) -> LRESULT {
        if msg == WM_NCDESTROY {
            // SAFETY: Removing our own subclass when the window is destroyed.
            unsafe {
                RemoveWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID);
                return DefSubclassProc(hwnd, msg, wparam, lparam);
            }
        }

        match msg {
            WM_NCCALCSIZE if wparam != 0 => {
                // SAFETY: When `wparam != 0`, `lparam` points to `NCCALCSIZE_PARAMS`.
                let params = unsafe { &mut *(lparam as *mut NCCALCSIZE_PARAMS) };
                // SAFETY: Queries maximized state of `hwnd`.
                if unsafe { IsZoomed(hwnd) } != 0 {
                    // Constrain maximized client area to monitor work area so edges are not clipped.
                    // SAFETY: Standard monitor info query for `hwnd`.
                    unsafe {
                        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                        let mut info: MONITORINFO = std::mem::zeroed();
                        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                        if GetMonitorInfoW(monitor, &mut info) != 0 {
                            let mut work = info.rcWork;
                            if work.left == info.rcMonitor.left
                                && work.top == info.rcMonitor.top
                                && work.right == info.rcMonitor.right
                                && work.bottom == info.rcMonitor.bottom
                            {
                                // Leave 1 px at the bottom for auto-hidden taskbar reveal.
                                work.bottom -= 1;
                            }
                            params.rgrc[0] = work;
                        }
                    }
                }
                0
            }
            WM_NCACTIVATE => {
                // Prevent Windows from painting a classic border flash on focus change.
                // SAFETY: Passing `-1` as `lparam` skips non-client repaint per Win32 docs.
                unsafe { DefSubclassProc(hwnd, msg, wparam, -1) }
            }
            WM_NCHITTEST => {
                // SAFETY: Queries maximized state and window bounds.
                let maximized = unsafe { IsZoomed(hwnd) } != 0;
                if !maximized {
                    let x = (lparam & 0xFFFF) as i16 as i32;
                    let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                    let mut rect = RECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    };
                    // SAFETY: Writes window screen coordinates into `rect`.
                    if unsafe { GetWindowRect(hwnd, &mut rect) } != 0 {
                        // SAFETY: Standard system metrics queries.
                        let padded = unsafe { GetSystemMetrics(SM_CXPADDEDBORDER) };
                        let border_x = (unsafe { GetSystemMetrics(SM_CXFRAME) } + padded).max(6);
                        let border_y = (unsafe { GetSystemMetrics(SM_CYFRAME) } + padded).max(6);

                        let on_left = x < rect.left + border_x;
                        let on_right = x >= rect.right - border_x;
                        let on_top = y < rect.top + border_y.min(6);
                        let on_bottom = y >= rect.bottom - border_y;

                        let hit = match (on_left, on_right, on_top, on_bottom) {
                            (true, _, true, _) => Some(HTTOPLEFT),
                            (_, true, true, _) => Some(HTTOPRIGHT),
                            (true, _, _, true) => Some(HTBOTTOMLEFT),
                            (_, true, _, true) => Some(HTBOTTOMRIGHT),
                            (true, _, _, _) => Some(HTLEFT),
                            (_, true, _, _) => Some(HTRIGHT),
                            (_, _, true, _) => Some(HTTOP),
                            (_, _, _, true) => Some(HTBOTTOM),
                            _ => None,
                        };
                        if let Some(code) = hit {
                            return code as LRESULT;
                        }
                    }
                }
                // SAFETY: Forward client-area hit testing to CPUI/winit.
                unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
            }
            _ => {
                // SAFETY: Forward all other messages untouched.
                unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
            }
        }
    }

    /// Updates frameless vs system frame mode at runtime for the current CPUI window.
    pub fn set_borderless(ui: &cpui::Ui<'_>, borderless: bool) {
        let Ok(handle) = ui.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let hwnd = win32.hwnd.get() as HWND;

        // SAFETY: CPUI lends us this thread's live window throughout the frame.
        // Only the frameless mode needs our subclass. It also removes itself on WM_NCDESTROY.
        unsafe {
            if borderless {
                if SetWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID, 0) == 0 {
                    return;
                }
            } else {
                RemoveWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID);
            }
            let corner = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                (&corner as *const i32).cast::<c_void>(),
                std::mem::size_of::<i32>() as u32,
            );
            let margins = if borderless {
                MARGINS {
                    cxLeftWidth: 0,
                    cxRightWidth: 0,
                    cyTopHeight: 0,
                    cyBottomHeight: 1,
                }
            } else {
                MARGINS {
                    cxLeftWidth: 0,
                    cxRightWidth: 0,
                    cyTopHeight: 0,
                    cyBottomHeight: 0,
                }
            };
            let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

#[cfg(target_os = "windows")]
pub use imp::set_borderless;

/// Other platforms configure the native frame at window creation.
#[cfg(not(target_os = "windows"))]
pub fn set_borderless(_ui: &cpui::Ui<'_>, _borderless: bool) {}
