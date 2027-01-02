# Changelog

## Unreleased

### Fixed

- Windows: drawn dialogs (Fluent, Ubuntu, macOS looks) stayed blank in Windows Sandbox with a
  virtualized GPU (vGPU), although their buttons worked. The client area of the window reached one
  pixel below the window, and nothing Direct2D presented to it got on the screen.

## 4.1.11

### Security

- Linux: zbus 5.19.1 (now the minimum), for RUSTSEC-2026-0724. Before 5.19.1, a D-Bus message
  with an unknown header field or flag made zbus stop reading from the connection. That cut off
  xdialog's appearance watcher (dark mode and accent colour, through the XDG desktop portal) and
  AccessKit's AT-SPI connection.

### Changed

- Dependencies: the lock file, including async-io 2.7.0, cc 1.15.0, kurbo 0.13.2, libc 0.2.192,
  smallvec 1.16.7, swash 0.2.11 (it now shares cosmic-text's skrifa, so skrifa 0.44 and
  read-fonts 0.41 drop out), tracing 0.1.45 and zlib-rs 0.6.10.

## 4.1.10

### Changed

- Dependencies (Linux/BSD software renderer): vello_cpu 0.5 and skrifa 0.50 (with glifo 0.6,
  vello_common 0.5 and read-fonts 0.47); skrifa 0.50 fixes a TrueType hinting bug (MIRP into the
  twilight zone). The lock file, including ahash 0.8.17, cc 1.14.0, getrandom 0.4.4,
  indexmap 2.15.0, socket2 0.6.7, tokio 1.54.2, tracing-core 0.1.37 and
  unicode-segmentation 1.14.0.

## 4.1.9

### Changed

- Dependencies: the lock file, including serde 1.0.230 (1.0.229 was yanked), owned_ttf_parser
  0.25.3 and ab_glyph 0.2.33 (owned_ttf_parser 0.25.1 was yanked for a soundness bug; Linux/BSD,
  via winit's Wayland decorations), serde_json 1.0.157 (RUSTSEC-2026-0649, -0650 and -0659;
  dev-dependency only), the accesskit crates (accesskit_winit 0.34.3), async-task 4.8.0,
  polling 3.12.0 and memchr 2.8.4.

## 4.1.8

### Changed

- Dependencies: the lock file, including pin-project-lite 0.2.19 (0.2.18 was yanked for a
  soundness bug), arrayvec 0.7.9, cc 1.12.0, clap 4.6.10, crc32fast 1.5.6, fearless_simd 1.3.0
  and zerocopy 0.8.66; xcap 0.9.11 (dev-dependency, macOS visual tests only).

## 4.1.7

### Changed

- Dependencies: the lock file, including bytes 1.12.2, hashbrown 0.17.2, the regex crates
  (1.13.2), pin-project 1.2.0 and zerocopy 0.8.64; xcap 0.9.10 (dev-dependency, macOS visual
  tests only).

## 4.1.6

### Changed

- Linux/BSD: the software renderer uses vello_cpu 0.4. Its glyph cache (glifo) now uses the same
  skrifa (0.49) as xdialog, so builds compile one fewer copy of skrifa and read-fonts.
- Dependencies: the lock file, including bumpalo 3.20.4 (a fix for undefined behaviour when
  zero-sized types are allocated on several threads, GHSA-j7wg-xg3h-2pr6), url 2.5.9
  (RUSTSEC-2026-0592; dev-dependency only), flate2 1.1.11 and syn 3.0.10.

## 4.1.5

### Changed

- Dependencies: the lock file, including async-executor 1.14.1 (1.14.0 was yanked for a
  use-after-free), log 0.4.35, rustix 1.1.6 and wasm-bindgen 0.2.130.

## 4.1.4

### Changed

- Dependencies: `ico` 0.6, `skrifa` 0.49 and the lock file (accesskit 0.25.2, smallvec 1.16.4).

## 4.1.3

### Changed

- Linux/BSD: the software renderer uses vello_cpu 0.3; `vello_common` is no longer a direct
  dependency.

## 4.1.2

### Fixed

- Windows: an executable linking the drawn backend starts on Windows 7 and 8 again. xdialog
  imported `SetThreadDpiAwarenessContext` (Windows 10 1607+) statically, so the loader refused the
  executable with `STATUS_ENTRYPOINT_NOT_FOUND` (0xC0000139); it is now resolved at run time and
  skipped where missing.

## 4.1.1

### Changed

- `ProgressDialogProxy` is `#[must_use]` (dropping it closes the dialog, so `show_progress(..)?;`
  now warns) and implements `Debug`.
- `ProgressDialogProxy::set_value` maps NaN and both infinities to 0 (`+inf` used to give 1.0).
- `icon_source`: PNG images and ICO frames over 1024 px are rejected or skipped, so an oversized PNG
  now gives no icon (an `.ico` falls back to its other frames).
- Win32 TaskDialog no longer needs a Common Controls v6 manifest in your executable: without one,
  xdialog activates v6 for its dialogs itself (an executable without the manifest used to fail to
  start once the TaskDialog backend was linked in).
- maccf-direct: the last button is the default (Return) button, as on every other backend.

### Fixed

- `MessageDialogProxy::wait_timeout(Duration::MAX)` no longer panics.
- Win32 TaskDialog: Esc and the close button report `WindowClosed` (with three or more buttons they
  reported `ButtonPressed(2)` and ran the progress callback), as does the implicit OK button of a
  dialog without buttons; a `TaskDialogIndirect` failure is reported as `SystemError`.
- windows-gnu: tests and examples link (the manifest linker flags are passed on MSVC only).
- `winit-host`: the waker is rearmed between runs, and dialog windows idle while occluded.

## 4.1.0

### Added

- `winit-host`: **the host outlives the runs of your event loop.** `XDialogBuilder::into_host(waker)`
  returns an `xdialog::host::XDialogHost`, created once per process, whose `wrap(&mut app)` adds
  the dialogs to the app of one run (a `HostedApp`, for `run_app_on_demand` or
  `pump_app_events`); a different app value per run is fine. A run's `exiting` closes its dialogs
  (`WindowClosed`) but keeps the host serving: requests made between runs are queued, the waker is
  called, and the next run shows them in its first `about_to_wait`. `XDialogHost::shutdown`
  (or dropping the host) ends xdialog for the process: queued requests and later calls get
  `NoBackendAvailable`. The `Destroyed` events of dialog windows closed at the end of a run (or at
  shutdown) are kept from your app in later runs too. New example `winit_host_on_demand`, new test
  `tests/winit_host_on_demand.rs`.
- `XDialogApp` (`into_host_app`) is now built on `XDialogHost` and keeps its behaviour: for a loop
  that runs once with `run_app`; its `exiting` shuts the host down (later calls
  `NoBackendAvailable`). New accessors `XDialogApp::host` / `host_mut`.

## 4.0.1

- Dependency updates: skrifa 0.47 (the software renderer, Linux and the BSDs).

## 4.0.0

The Linux backend was rewritten on winit with xdialog's own small drawing layer, which also
brings a Fluent (WinUI 3) look to Windows. Each OS draws through its own renderer: Direct2D and
DirectWrite on Windows, CoreGraphics and CoreText on macOS, and a pure Rust software renderer
(vello_cpu and cosmic-text, no GPU) on Linux and the BSDs. The backend is now chosen at runtime,
and xdialog can run inside a winit event loop your application owns. The Linux dialogs keep the
look of 3.x: same layout, Ubuntu font, colours, metrics, animations and keyboard behaviour.

### Breaking changes

- **macOS now shows the drawn `MacOS` look by default** instead of AppKit: the alert of macOS 11
  (Big Sur) to 15 (Sequoia), with the system font, the translucent alert material, the system
  accent colour and the system's alert icons. On macOS 26 (Tahoe) and later it draws Tahoe's
  alert instead: left-aligned, capsule buttons, rounder corners and the Liquid Glass material.
  Both styles show an indeterminate progress bar as a capsule sliding side to side. Use
  `XDialogBuilder::new().with_backend(XDialogBackend::AppKit)` for the previous behaviour.

- **Windows 10 and later now show the Fluent look by default** instead of Win32 TaskDialog
  (falling back to TaskDialog if the drawn backend fails). Older Windows keep TaskDialog. Use
  `XDialogBuilder::new().with_backend(XDialogBackend::Win32)` for the previous behaviour.
- **Rust 1.95** is now required on every platform. winit 0.30 is always compiled, softbuffer on
  Linux and macOS.
- **One winit loop per process:** with a drawn backend (Fluent, Ubuntu or MacOS; the default everywhere but older Windows)
  `XDialogBuilder::run*` owns a winit 0.30 event loop. An application with its own winit loop must
  use `winit-host` instead.
- **New error variant `XDialogError::BlockingCallOnUiThread`.** A blocking dialog call
  (`show_message*`) made on xdialog's UI thread, e.g. from a progress button callback of the
  drawn or AppKit backends, used to deadlock; it now returns this error. (Win32 TaskDialog
  callbacks run on the dialog's own thread and are unaffected.)
- **`show_message` no longer blocks.** It returns a `MessageDialogProxy` at once:
  `wait()` blocks for the result, `wait_timeout(d)` replaces the `timeout` parameter (it closes
  the dialog and returns `TimeoutElapsed`), `try_result()` checks without blocking, the proxy is a
  `Future`, and dropping it closes the dialog. It works on xdialog's UI thread, e.g. a
  `winit-host` app's event-loop thread. Errors (no backend, the dialog couldn't be created) are
  the proxy's result. Replace `show_message(options, None)` with `show_message(options).wait()`.
  The `show_message_*` shortcuts still block. With `maccf-direct`, a message box that can't be
  created now returns `SystemError` instead of `WindowClosed`.
- **`XDialogOptions` has a new field, `icon_source`, and `XDialogIcon` a new variant, `Custom`**
  (see Added). Struct literals need `icon_source: None` (or `..Default::default()`), exhaustive
  `match`es on `XDialogIcon` a `Custom` arm.
- **`XDialogError` is now `#[non_exhaustive]`**, so future variants are not breaking changes.
  Exhaustive `match`es need a wildcard arm.
- Dialog calls after the backend has shut down (the builder's event loop ended, or the
  host app exited) now return `XDialogError::NoBackendAvailable` instead of
  `SendFailed`. `NoBackendAvailable` is also returned when the chosen `XDialogBackend` can't run
  here.
- Internal plumbing is no longer public: `DialogMessageRequest`, `CreationSender`,
  `ProgressButtonCallback` and `XDialogError::SendFailed` were removed from the API.
- `XDialogError::NoResult` now carries `std::sync::mpsc::RecvError` (the `oneshot` dependency was
  dropped).
- **The skia backend was removed**, together with the `skia-instrumentation` feature, the hidden
  `xdialog::pixels` module and the `skia_bench` example. Dependencies dropped: tiny-skia,
  enum-map, mina, multiversion, sysinfo, oneshot, widestring, block2. cosmic-text is now used on
  Linux and the BSDs only.

### Added

- `XDialogBackend` and `XDialogBuilder::with_backend`: choose the backend at runtime. `Auto` (the
  default) is Fluent with a Win32 TaskDialog fallback on Windows 10+, Win32 on older Windows,
  Ubuntu on Linux (`NoBackendAvailable` without a display server) and MacOS on macOS. `Fluent`,
  `Ubuntu` and `MacOS` run wherever winit does.
- Fluent backend: WinUI 3 ContentDialog-style dialogs (Segoe UI Variable, system accent colour,
  light/dark), drawn with Direct2D and DirectWrite on Windows. The keyboard focus visual appears
  only after keyboard navigation, not when the dialog opens.
- MacOS backend: the macOS 11-15 alert (SF Pro, centred icon and text, accent default button,
  stacked buttons when they don't fit side by side), drawn with CoreGraphics and CoreText over the
  translucent alert material, with the system's alert icons and accent colour. Return activates
  the default button, Space the focused one.
- `winit-host` feature: `XDialogBuilder::into_host_app(app, waker)` wraps your winit
  `ApplicationHandler` in an `xdialog::host::XDialogApp` that runs xdialog's dialogs inside the
  event loop your application owns, with no xdialog code in your handler: it handles the dialog
  windows' events, merges their wake-up deadline into your control flow and closes the dialogs on
  `exiting`; everything else is forwarded. xdialog creates its windows through your `ActiveEventLoop`;
  `xdialog::host::winit` re-exports its winit 0.30 so your loop uses the same version. `AppKit` is
  not available in host mode (it needs its own loop). See
  `examples/winit_host.rs`.
- `XDialogOptions::icon_source` (`XDialogIconSource::File` or `::Bytes`: an `.ico`, `.png` or
  `.icns` image) and `XDialogIcon::Custom`, for the drawn backends (Fluent, Ubuntu, MacOS): the image is
  the dialog's window and taskbar icon (Windows, X11; not Wayland or macOS), and `Custom` shows it
  in the dialog in place of the severity icon. `Custom` without a usable image shows no icon; an
  image that can't be read or decoded is logged and ignored. Win32 TaskDialog, AppKit and
  `maccf-direct` ignore the icon source and show no icon for `Custom`. Each use (title bar,
  taskbar, dialog) gets the icon file's frame nearest its size. Adds the `ico` and `icns`
  dependencies.
- `XDialogTheme` is now `Copy` and `Default` (`SystemDefault`).
- `XDialogError` is now `Clone`.
- Text is shaped by the platform (DirectWrite, CoreText, or cosmic-text with HarfRust on Linux):
  complex scripts and right-to-left text (Arabic, Hebrew) are laid out correctly, each paragraph
  aligned by its own direction.
- Colour emoji on every OS: COLR on Windows, sbix on macOS, COLR and CBDT (e.g. Noto Color Emoji)
  on Linux.
- System font fallback for characters the theme's font lacks. Windows and macOS use the system's
  fonts and bundle none; Linux bundles the Ubuntu font and scans the system's fonts on a
  background thread.
- Accessibility for the drawn backends (AccessKit): screen readers see each dialog (title, heading
  and body), its icon, texts, buttons and progress bar (value in percent), follow the keyboard
  focus and can press the buttons (UI Automation on Windows, AT-SPI on Linux, NSAccessibility on
  macOS). Always on; the tree is built on demand, when an assistive technology asks for it.

### Changed

- Linux: the XDG desktop portal (dark mode, accent colour) is read on a background thread, and
  changes are applied to open dialogs.
- `XDialogBuilder::run*` no longer hangs when another handler (`init_win32_direct`, `into_host_app`)
  was installed first: it runs `main` and the requests go to that handler, which it no longer
  shuts down when `main` returns. A panic in `main` no longer leaves the event loop running: the
  backend is stopped and the panic resumed.
- Progress dialogs shown from xdialog's UI thread (`show_progress*` inside a drawn-backend or
  AppKit callback) return their proxy at once; the window is created on the next loop iteration.
- macOS: `show_progress*` from an AppKit button callback no longer deadlocks (it returns its proxy
  at once), and `show_message*` there returns `BlockingCallOnUiThread` instead of deadlocking.

### Known limitations

The drawn looks are close, not pixel-identical, across OSes: fonts and text metrics come from
each platform's text engine, so dialog sizes can differ by a few pixels. See
[The drawn backends](README.md#the-drawn-backends). Text rendering on Linux differs slightly from
3.x (vello_cpu instead of tiny-skia).

### Tests and CI

- The drawn looks are pinned by deterministic offscreen goldens (`tests/offscreen.rs`), stored per
  renderer under `tests/visual_references/offscreen/<renderer>/`. The software renderer's goldens
  are always compared; the Direct2D and CoreGraphics ones only on a machine whose fonts and OS
  version match the recorded `FONT_ID`. On-screen captures remain for Win32 TaskDialog, AppKit and
  the Linux default (X11 and Wayland).
- CI checks that Windows and macOS builds never compile the software renderer, its text stack or
  the bundled fonts.
