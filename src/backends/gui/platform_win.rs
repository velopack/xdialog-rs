//! Windows specifics for the drawn backends: thread DPI awareness, the dark title bar, the client
//! area, registry reads, OS version.
//!
//! Never mutates process-wide state: DPI awareness is set per thread and restored by a guard.
//! No WinRT (see the MTA factory-cache crash note), so the accent comes from the registry.

use std::sync::OnceLock;

use windows::core::{s, w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, REG_ROUTINE_FLAGS, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, DefWindowProcW, GetPropW, GetWindowLongPtrW, RemovePropW, SetPropW, SetWindowLongPtrW, SetWindowPos, GWLP_WNDPROC,
    NCCALCSIZE_PARAMS, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WM_NCCALCSIZE, WM_NCDESTROY, WNDPROC,
};

type SetThreadDpiAwarenessContextFn = unsafe extern "system" fn(DPI_AWARENESS_CONTEXT) -> DPI_AWARENESS_CONTEXT;

/// `SetThreadDpiAwarenessContext` (Windows 10 1607+), resolved at run time rather than imported so
/// the binary still loads on older Windows, where it is `None`. Resolved once per process.
fn set_thread_dpi_awareness_context() -> Option<SetThreadDpiAwarenessContextFn> {
    static F: OnceLock<Option<SetThreadDpiAwarenessContextFn>> = OnceLock::new();
    *F.get_or_init(|| {
          // SAFETY: plain loader calls; user32 stays loaded for the life of the process.
          unsafe {
              let module = LoadLibraryW(w!("user32.dll")).ok()?;
              let f = GetProcAddress(module, s!("SetThreadDpiAwarenessContext"))?;
              // SAFETY: the documented signature of `SetThreadDpiAwarenessContext`.
              Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, SetThreadDpiAwarenessContextFn>(f))
          }
      })
}

/// Sets the calling thread's DPI awareness to per-monitor v2 and restores the previous context
/// when dropped (builder mode runs on the user's main thread).
pub(crate) struct ThreadDpiGuard {
    prev: DPI_AWARENESS_CONTEXT,
}

impl ThreadDpiGuard {
    pub(crate) fn per_monitor_v2() -> Self {
        // A null `prev` (no such function, or an invalid return) is handled by not restoring.
        let prev = match set_thread_dpi_awareness_context() {
            // SAFETY: plain Win32 call on the current thread.
            Some(f) => unsafe { f(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) },
            None => DPI_AWARENESS_CONTEXT::default(),
        };
        ThreadDpiGuard { prev }
    }
}

impl Drop for ThreadDpiGuard {
    fn drop(&mut self) {
        if !self.prev.0.is_null() {
            // SAFETY: restores the context returned by the matching Set call on this thread.
            if let Some(f) = set_thread_dpi_awareness_context() {
                unsafe { f(self.prev) };
            }
        }
    }
}

fn hwnd(window: &winit::window::Window) -> Option<HWND> {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut core::ffi::c_void)),
        _ => None,
    }
}

/// Dark or light title bar (DWMWA_USE_IMMERSIVE_DARK_MODE). Failures (older Windows) are ignored.
pub(crate) fn set_dark_titlebar(window: &winit::window::Window, dark: bool) {
    let Some(hwnd) = hwnd(window) else { return };
    let dark: i32 = dark as i32;
    // SAFETY: the attribute pointer references a local of the documented size; `hwnd` is the live
    // window borrowed from the caller.
    unsafe {
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, (&dark as *const i32).cast(), 4);
    }
}

/// Window property: the window procedure [`client_inside_proc`] replaced.
const PREV_PROC: PCWSTR = w!("xdialog.prev_wndproc");

/// Keep the client area inside the window; call before the window is shown.
///
/// For the shadow of an undecorated window winit moves the client area down one pixel
/// (`WM_NCCALCSIZE`), so its last row lies below the window's bottom edge. Nobody can see that row,
/// but with a paravirtualized GPU (Windows Sandbox with vGPU) nothing Direct2D presents to such a
/// client area reaches the screen: the dialog stays blank, and `EndDraw` still succeeds. This cuts
/// the row off. The window keeps its size and look; its client area is one pixel lower than it.
pub(crate) fn keep_client_inside(window: &winit::window::Window) {
    let Some(hwnd) = hwnd(window) else { return };
    // SAFETY: a live window of this thread; the new procedure forwards to the one it replaces,
    // which is stored first.
    unsafe {
        let prev = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
        if prev == 0 || SetPropW(hwnd, PREV_PROC, Some(HANDLE(prev as *mut core::ffi::c_void))).is_err() {
            return;
        }
        SetWindowLongPtrW(hwnd, GWLP_WNDPROC, client_inside_proc as *const () as usize as _);
        // Compute the client area again.
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

/// The window procedure [`keep_client_inside`] installs.
unsafe extern "system" fn client_inside_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: the property holds the previous window procedure (or nothing: `None`).
    let prev = std::mem::transmute::<*mut core::ffi::c_void, WNDPROC>(GetPropW(hwnd, PREV_PROC).0);
    if prev.is_none() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    match msg {
        WM_NCCALCSIZE if wparam.0 != 0 => {
            // SAFETY: what `lparam` points to for this message. `rgrc[0]` is the window's new
            // rectangle on entry and its client area's on return.
            let params = lparam.0 as *mut NCCALCSIZE_PARAMS;
            let bottom = (*params).rgrc[0].bottom;
            let result = CallWindowProcW(prev, hwnd, msg, wparam, lparam);
            (*params).rgrc[0].bottom = (*params).rgrc[0].bottom.min(bottom);
            return result;
        }
        WM_NCDESTROY => {
            let _ = RemovePropW(hwnd, PREV_PROC);
        }
        _ => {}
    }
    CallWindowProcW(prev, hwnd, msg, wparam, lparam)
}

/// A registry value of at most 64 bytes (the values read here: a DWORD, the 32-byte accent palette).
fn reg_get(subkey: &str, value: &str, flags: REG_ROUTINE_FLAGS) -> Option<Vec<u8>> {
    let (k, v) = (HSTRING::from(subkey), HSTRING::from(value));
    let mut buf = [0u8; 64];
    let mut size = buf.len() as u32;
    // SAFETY: `buf` has `size` writable bytes, which is what we report; the HSTRINGs are
    // NUL-terminated and outlive the call.
    let err = unsafe { RegGetValueW(HKEY_CURRENT_USER, &k, &v, flags, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) };
    (err == ERROR_SUCCESS).then(|| buf[..size as usize].to_vec())
}

pub(crate) fn read_hkcu_dword(subkey: &str, value: &str) -> Option<u32> {
    let b = reg_get(subkey, value, RRF_RT_REG_DWORD)?;
    Some(u32::from_le_bytes(b.get(..4)?.try_into().ok()?))
}

pub(crate) fn read_hkcu_binary(subkey: &str, value: &str) -> Option<Vec<u8>> {
    reg_get(subkey, value, RRF_RT_REG_BINARY)
}

/// Windows 10 or later, from `RtlGetVersion` (not subject to the manifest's version lie). Cached.
pub(crate) fn windows_10_or_later() -> bool {
    static WIN10: OnceLock<bool> = OnceLock::new();
    *WIN10.get_or_init(|| {
              let mut info = windows::Win32::System::SystemInformation::OSVERSIONINFOW {
            dwOSVersionInfoSize: size_of::<windows::Win32::System::SystemInformation::OSVERSIONINFOW>() as u32,
            ..Default::default()
        };
              // SAFETY: `info` is a writable OSVERSIONINFOW with its size field set, as required.
              // On failure the struct stays zeroed (reads as < 10: the TaskDialog side).
              let _ = unsafe { windows::Wdk::System::SystemServices::RtlGetVersion(&mut info) };
              info.dwMajorVersion >= 10
          })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_reads_dont_fail_hard() {
        // Values may be missing on CI; the calls must just not panic.
        let _ = read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme");
        let _ = read_hkcu_binary(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent", "AccentPalette");
        assert!(read_hkcu_dword(r"Software\xdialog-does-not-exist", "Nope").is_none());
    }

    #[test]
    fn windows_version_is_read() {
        // CI and dev machines run Windows 10+ (Rust's tier-1 MSVC std requires it).
        assert!(windows_10_or_later());
    }

    #[test]
    fn dpi_guard_restores() {
        use windows::Win32::UI::HiDpi::{AreDpiAwarenessContextsEqual, GetThreadDpiAwarenessContext};
        // SAFETY: thread-local DPI context queries.
        unsafe {
            let before = GetThreadDpiAwarenessContext();
            {
                let _g = ThreadDpiGuard::per_monitor_v2();
                assert!(AreDpiAwarenessContextsEqual(GetThreadDpiAwarenessContext(), DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).as_bool());
            }
            assert!(AreDpiAwarenessContextsEqual(GetThreadDpiAwarenessContext(), before).as_bool());
        }
    }
}
