//! Windows: the client area of a drawn dialog's window stays inside the window. With a
//! paravirtualized GPU (Windows Sandbox with vGPU) a client area that reaches below the window
//! stays blank, whatever is drawn. Shows a real window. `harness = false`, like the other tests
//! that run the event loop.

#[cfg(windows)]
mod common;

#[cfg(not(windows))]
fn main() {
    println!("client_area: skipped (Windows only)");
}

#[cfg(windows)]
fn main() {
    common::harness("client_area", std::time::Duration::from_secs(20));
    xdialog::XDialogBuilder::new().with_backend(xdialog::XDialogBackend::Fluent).run(windows_only::run);
    println!("client_area: ok");
}

#[cfg(windows)]
mod windows_only {
    use std::time::{Duration, Instant};

    use windows::core::HSTRING;
    use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetClientRect, GetWindowRect, SendMessageW, WM_DPICHANGED};

    pub fn run() {
        let title = format!("xdialog client area {}", std::process::id());
        let progress = xdialog::show_progress(&title, "Client area", "Short", xdialog::XDialogIcon::Information).unwrap();
        // SAFETY: a plain lookup by title.
        let hwnd = wait_for("the window", || unsafe { FindWindowW(None, &HSTRING::from(&title)) }.ok());
        let opened = assert_client_inside(hwnd, "opened");

        progress.set_text("A longer text that wraps and makes the window grow. ".repeat(6)).unwrap();
        let grown = wait_for("the window to grow", || Some(window_rect(hwnd)).filter(|r| height(r) > height(&opened)));
        assert_eq!(assert_client_inside(hwnd, "grown"), grown);

        // As if moved to a monitor with another scale and back: the size survives.
        // SAFETY: our own window.
        let dpi = unsafe { GetDpiForWindow(hwnd) };
        for _ in 0..3 {
            change_dpi(hwnd, dpi * 3 / 2);
            let scaled = assert_client_inside(hwnd, "scaled");
            assert_eq!(height(&scaled), (height(&grown) as f64 * 1.5).round() as i32, "scaled by 1.5");
            change_dpi(hwnd, dpi);
            assert_eq!(height(&assert_client_inside(hwnd, "scaled back")), height(&grown), "scaled back");
        }
        progress.close().unwrap();
    }

    fn wait_for<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
        let start = Instant::now();
        loop {
            if let Some(v) = f() {
                return v;
            }
            assert!(start.elapsed() < Duration::from_secs(5), "waited too long for {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The system's message for a window that gets another DPI.
    fn change_dpi(hwnd: HWND, dpi: u32) {
        let suggested = window_rect(hwnd);
        // SAFETY: the rectangle outlives the call, which returns once the window handled it.
        unsafe { SendMessageW(hwnd, WM_DPICHANGED, Some(WPARAM((dpi | dpi << 16) as usize)), Some(LPARAM(&suggested as *const RECT as isize))) };
    }

    fn height(r: &RECT) -> i32 {
        r.bottom - r.top
    }

    fn window_rect(hwnd: HWND) -> RECT {
        let mut r = RECT::default();
        // SAFETY: an out-pointer to a local.
        unsafe { GetWindowRect(hwnd, &mut r).unwrap() };
        r
    }

    /// Returns the window's rectangle.
    fn assert_client_inside(hwnd: HWND, when: &str) -> RECT {
        let (window, mut client, mut origin) = (window_rect(hwnd), RECT::default(), POINT::default());
        // SAFETY: out-pointers to locals.
        unsafe {
            GetClientRect(hwnd, &mut client).unwrap();
            assert!(ClientToScreen(hwnd, &mut origin).as_bool());
        }
        let client = RECT { left: origin.x, top: origin.y, right: origin.x + client.right, bottom: origin.y + client.bottom };
        assert!(client.left >= window.left && client.top >= window.top && client.right <= window.right && client.bottom <= window.bottom,
                "{when}: the client area {client:?} reaches outside the window {window:?}");
        // Nothing else of the window is lost: only the row above the client area (the shadow's).
        assert!(client.right - client.left == window.right - window.left && height(&window) - height(&client) <= 1,
                "{when}: the client area {client:?} doesn't fill the window {window:?}");
        window
    }
}
