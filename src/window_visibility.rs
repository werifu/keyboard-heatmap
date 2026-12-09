use eframe::{egui, Frame};

#[cfg(target_os = "windows")]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[cfg(target_os = "windows")]
pub use windows::{remember_main_window, restore_main_window};

#[cfg(not(target_os = "windows"))]
pub fn remember_main_window(_frame: &Frame) {}

pub fn set_window_visibility(_frame: &Frame, ctx: &egui::Context, visible: bool) {
    #[cfg(target_os = "windows")]
    windows::set_native_window_visibility(_frame, visible);

    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(visible));
    if visible {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }
}

#[cfg(target_os = "windows")]
mod windows {
    use super::*;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use windows_sys::Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{
            IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow, SW_HIDE, SW_RESTORE,
        },
    };

    static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);

    pub fn remember_main_window(frame: &Frame) {
        let Ok(handle) = frame.window_handle() else {
            return;
        };

        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return;
        };

        MAIN_HWND.store(handle.hwnd.get() as isize, Ordering::Relaxed);
    }

    /// Show the main window natively. Needed because a hidden window never
    /// receives `WM_PAINT`, so egui's `update()` would never run to process
    /// tray commands while the window is hidden.
    pub fn restore_main_window() {
        let raw = MAIN_HWND.load(Ordering::Relaxed);
        if raw == 0 {
            return;
        }
        let hwnd = raw as HWND;
        unsafe {
            if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd);
        }
    }

    pub fn set_native_window_visibility(frame: &Frame, visible: bool) {
        let Ok(handle) = frame.window_handle() else {
            return;
        };

        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return;
        };

        let hwnd = handle.hwnd.get() as HWND;
        unsafe {
            ShowWindow(hwnd, if visible { SW_RESTORE } else { SW_HIDE });
            if visible {
                SetForegroundWindow(hwnd);
            }
        }
    }
}
