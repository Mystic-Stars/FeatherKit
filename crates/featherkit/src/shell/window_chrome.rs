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
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmExtendFrameIntoClientArea,
        DwmSetWindowAttribute,
    };
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
    };
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Controls::MARGINS;
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumThreadWindows, GW_OWNER, GWL_STYLE, GetClassNameW, GetSystemMetrics, GetWindow,
        GetWindowLongW, GetWindowRect, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTLEFT, HTRIGHT,
        HTTOP, HTTOPLEFT, HTTOPRIGHT, IsZoomed, NCCALCSIZE_PARAMS, SM_CXFRAME, SM_CXPADDEDBORDER,
        SM_CYFRAME, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SWP_FRAMECHANGED, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos, ShowWindow, WM_MBUTTONDOWN,
        WM_MBUTTONUP, WM_NCACTIVATE, WM_NCCALCSIZE, WM_NCDESTROY, WM_NCHITTEST, WS_CAPTION,
        WS_THICKFRAME,
    };

    const SUBCLASS_ID: usize = 0xFE47_0001;

    static ATTACHED_HWND: AtomicIsize = AtomicIsize::new(0);
    static BORDERLESS: AtomicBool = AtomicBool::new(false);
    static MIDDLE_PRESSED: AtomicBool = AtomicBool::new(false);
    static MIDDLE_RELEASED: AtomicBool = AtomicBool::new(false);

    struct FindState {
        exact: HWND,
        fallback: HWND,
    }

    unsafe extern "system" fn enum_thread_proc(hwnd: HWND, lparam: LPARAM) -> i32 {
        // SAFETY: `lparam` points to a valid `FindState` on `find_main_hwnd`'s stack frame.
        let state = unsafe { &mut *(lparam as *mut FindState) };

        // Skip owned windows (dialogs, tooltips, IME helpers).
        // SAFETY: Win32 query on enumerated window handle.
        if !unsafe { GetWindow(hwnd, GW_OWNER) }.is_null() {
            return 1;
        }

        // SAFETY: Win32 style query on enumerated window handle.
        let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32;
        if (style & WS_CAPTION) == 0 || (style & WS_THICKFRAME) == 0 {
            return 1;
        }

        let mut class_buf = [0u16; 64];
        // SAFETY: Valid buffer passed to `GetClassNameW`.
        let len = unsafe { GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32) };
        if len > 0 {
            let class_name = String::from_utf16_lossy(&class_buf[..len as usize]);
            if class_name == "Window Class" {
                state.exact = hwnd;
                return 0;
            }
        }
        if state.fallback.is_null() {
            state.fallback = hwnd;
        }
        1
    }

    fn find_main_hwnd() -> HWND {
        let mut state = FindState {
            exact: std::ptr::null_mut(),
            fallback: std::ptr::null_mut(),
        };
        // SAFETY: Enumerates windows owned by the current UI thread with stack-local `FindState`.
        unsafe {
            EnumThreadWindows(
                GetCurrentThreadId(),
                Some(enum_thread_proc),
                (&mut state as *mut FindState) as LPARAM,
            );
        }
        if !state.exact.is_null() {
            state.exact
        } else {
            state.fallback
        }
    }

    fn current_hwnd() -> HWND {
        ATTACHED_HWND.load(Ordering::Acquire) as HWND
    }

    unsafe extern "system" fn subclass_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _uid: usize,
        _ref_data: usize,
    ) -> LRESULT {
        if msg == WM_NCDESTROY {
            ATTACHED_HWND.store(0, Ordering::Release);
            MIDDLE_PRESSED.store(false, Ordering::Release);
            MIDDLE_RELEASED.store(false, Ordering::Release);
            // SAFETY: Removing our own subclass when the window is destroyed.
            unsafe {
                RemoveWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID);
                return DefSubclassProc(hwnd, msg, wparam, lparam);
            }
        }

        if msg == WM_MBUTTONDOWN {
            MIDDLE_PRESSED.store(true, Ordering::Release);
            // SAFETY: Requests a repaint of our own client area so the UI reads the event.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        } else if msg == WM_MBUTTONUP {
            MIDDLE_RELEASED.store(true, Ordering::Release);
            // SAFETY: Requests a repaint of our own client area so the UI reads the event.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }

        if !BORDERLESS.load(Ordering::Acquire) {
            // SAFETY: Forwarding to the original window procedure chain.
            return unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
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

    fn apply_frame(hwnd: HWND, borderless: bool) {
        if hwnd.is_null() {
            return;
        }
        BORDERLESS.store(borderless, Ordering::Release);

        // SAFETY: Configures DWM shadow/corner attributes and forces non-client recalculation.
        unsafe {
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

    pub fn attach_and_apply(borderless: bool) {
        if !current_hwnd().is_null() {
            set_borderless(borderless);
            return;
        }
        let hwnd = find_main_hwnd();
        if hwnd.is_null() {
            return;
        }
        // SAFETY: Attaches our subclass to the main window created by winit on this thread.
        let ok = unsafe { SetWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID, 0) } != 0;
        if ok {
            ATTACHED_HWND.store(hwnd as isize, Ordering::Release);
            apply_frame(hwnd, borderless);
        }
    }

    pub fn set_borderless(borderless: bool) {
        let hwnd = current_hwnd();
        if hwnd.is_null() {
            attach_and_apply(borderless);
            return;
        }
        apply_frame(hwnd, borderless);
    }

    pub fn is_maximized() -> bool {
        let hwnd = current_hwnd();
        if hwnd.is_null() {
            return false;
        }
        // SAFETY: Queries whether `hwnd` is maximized.
        unsafe { IsZoomed(hwnd) != 0 }
    }

    pub fn minimize() {
        let hwnd = current_hwnd();
        if !hwnd.is_null() {
            // SAFETY: Minimizes the application's own window.
            unsafe {
                ShowWindow(hwnd, SW_MINIMIZE);
            }
        }
    }

    pub fn toggle_maximize() {
        let hwnd = current_hwnd();
        if !hwnd.is_null() {
            // SAFETY: Toggles maximized / restored state on the application's own window.
            unsafe {
                let cmd = if IsZoomed(hwnd) != 0 {
                    SW_RESTORE
                } else {
                    SW_MAXIMIZE
                };
                ShowWindow(hwnd, cmd);
            }
        }
    }

    pub fn take_middle_events() -> (bool, bool) {
        (
            MIDDLE_PRESSED.swap(false, Ordering::AcqRel),
            MIDDLE_RELEASED.swap(false, Ordering::AcqRel),
        )
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    pub fn attach_and_apply(_borderless: bool) {}
    pub fn set_borderless(_borderless: bool) {}
    pub fn is_maximized() -> bool {
        false
    }
    pub fn minimize() {}
    pub fn toggle_maximize() {}
    pub fn take_middle_events() -> (bool, bool) {
        (false, false)
    }
}

/// Attaches to the main native window (once) and applies the requested borderless state.
pub fn attach_and_apply(borderless: bool) {
    imp::attach_and_apply(borderless);
}

/// Updates frameless vs system frame mode at runtime.
pub fn set_borderless(borderless: bool) {
    imp::set_borderless(borderless);
}

/// Returns whether the main window is currently maximized.
pub fn is_maximized() -> bool {
    imp::is_maximized()
}

/// Minimizes the main window.
pub fn minimize() {
    imp::minimize();
}

/// Toggles the main window between maximized and restored states.
pub fn toggle_maximize() {
    imp::toggle_maximize();
}

/// Consumes pending middle mouse button `(pressed, released)` events from the native window proc.
pub fn take_middle_events() -> (bool, bool) {
    imp::take_middle_events()
}
