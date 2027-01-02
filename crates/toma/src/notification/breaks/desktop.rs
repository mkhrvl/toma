//! The windowless Rune host has no live display list before its first overlay.
#![allow(unsafe_code)]
use rune::{OverlayHandle, OverlayInput, raw_window_handle::RawWindowHandle};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, RECT},
    Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR},
    UI::{
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE},
        WindowsAndMessaging::{
            GWL_EXSTYLE, GetForegroundWindow, GetWindowLongW, GetWindowThreadProcessId,
            SetForegroundWindow, SetWindowLongW, WS_EX_TRANSPARENT,
        },
    },
};

pub(super) fn monitors() -> Vec<isize> {
    unsafe extern "system" fn collect(
        monitor: HMONITOR,
        _: HDC,
        _: *mut RECT,
        data: LPARAM,
    ) -> i32 {
        // SAFETY: EnumDisplayMonitors calls synchronously with our exclusive vector.
        unsafe { (&mut *(data as *mut Vec<isize>)).push(monitor as isize) };
        1
    }
    let mut ids = Vec::new();
    // SAFETY: Both null arguments request the whole desktop. Handles are borrowed.
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(collect),
            (&mut ids as *mut Vec<isize>) as LPARAM,
        );
    }
    if let rune::DisplayTarget::Native(rune::NativeDisplayId::Windows(active)) =
        super::foreground_monitor()
    {
        ids.sort_by_key(|id| *id != active);
    }
    ids
}

pub(super) fn intercept_clicks<T: 'static>(handle: &OverlayHandle<T>, intercept: bool) {
    handle.set_input(if intercept {
        OverlayInput::All
    } else {
        OverlayInput::None
    });
    // Rune updates this flag by sampling the cursor. GetCursorPos can fail on an
    // inactive desktop, leaving the previous policy in place across a transition.
    let _ = handle.with_raw_handle(|window| {
        if let RawWindowHandle::Win32(raw) = window.as_raw() {
            let hwnd = raw.hwnd.get() as HWND;
            // SAFETY: Rune lends our live overlay on its owning UI thread for this closure.
            unsafe {
                let style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
                let next = if intercept {
                    style & !WS_EX_TRANSPARENT
                } else {
                    style | WS_EX_TRANSPARENT
                };
                if style != 0 && style != next {
                    SetWindowLongW(hwnd, GWL_EXSTYLE, next as i32);
                }
            }
        }
    });
}

pub(super) fn escape_down() -> bool {
    // SAFETY: Only check the high bit of Escape while tracking a local key press.
    unsafe { GetAsyncKeyState(VK_ESCAPE.into()) < 0 }
}

#[derive(Default)]
pub(super) struct Workspace(HWND);
impl Workspace {
    pub fn save(&mut self) {
        // SAFETY: Borrowed window handle, only used with Windows APIs.
        self.0 = unsafe { GetForegroundWindow() };
    }
    pub fn restore(&mut self) {
        let target = std::mem::take(&mut self.0);
        if target.is_null() {
            return;
        }
        // SAFETY: Windows validates the borrowed handles. Don't override an app switch.
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
            if pid == std::process::id() {
                SetForegroundWindow(target);
            }
        }
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        self.restore();
    }
}
