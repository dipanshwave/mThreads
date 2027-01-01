//! Starting the GUI on any machine: tries each graphics backend in turn, and makes sure a
//! failed start leaves a log file and an error window instead of nothing at all.
//!
//! On Windows the order is OpenGL -> DirectX 12 -> DirectX 12 on the CPU (WARP, which is part
//! of Windows, so it needs no graphics driver). Each attempt runs in a fresh process, because a
//! half-initialised window system cannot be reused safely. Linux only has the OpenGL backend.

use crate::app::App;
use crate::settings::Settings;
use eframe::egui;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Picks the first backend to try: `opengl`, `directx` or `software`.
const ENV_RENDERER: &str = "MTHREADS_RENDERER";
const ISSUES: &str = "https://github.com/dipanshwave/mThreads/issues";
const MAX_LOG: u64 = 256 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Renderer {
    OpenGl,
    DirectX,
    /// DirectX drawn by the CPU.
    Software,
}

impl Renderer {
    const ALL: [Renderer; 3] = [Renderer::OpenGl, Renderer::DirectX, Renderer::Software];

    fn id(self) -> &'static str {
        match self {
            Renderer::OpenGl => "opengl",
            Renderer::DirectX => "directx",
            Renderer::Software => "software",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        Self::ALL
            .into_iter()
            .filter(|r| cfg!(windows) || *r == Renderer::OpenGl)
            .find(|r| r.id().eq_ignore_ascii_case(s))
    }

    /// What to try when this one fails.
    fn next(self) -> Option<Self> {
        match self {
            _ if !cfg!(windows) => None,
            Renderer::OpenGl => Some(Renderer::DirectX),
            Renderer::DirectX => Some(Renderer::Software),
            Renderer::Software => None,
        }
    }
}

// ---------- remembering which backend works ----------

/// A small state file, `<app version> <trying|use> <renderer>`. "trying" is written before
/// graphics start and replaced once a frame was drawn, so finding it at launch means the last
/// start died inside the graphics driver. A new app version starts over with OpenGL.
fn first_renderer(state: &str) -> Renderer {
    let mut words = state.split_whitespace();
    if words.next() != Some(env!("CARGO_PKG_VERSION")) {
        return Renderer::OpenGl;
    }
    let mode = words.next();
    let Some(r) = words.next().and_then(Renderer::parse) else {
        return Renderer::OpenGl;
    };
    match mode {
        Some("trying") => r.next().unwrap_or(r),
        Some("use") => r,
        _ => Renderer::OpenGl,
    }
}

fn state_file() -> PathBuf {
    Settings::dir().join("renderer.txt")
}

fn write_state(mode: &str, r: Renderer) {
    let _ = std::fs::create_dir_all(Settings::dir());
    let text = format!("{} {} {}\n", env!("CARGO_PKG_VERSION"), mode, r.id());
    let _ = std::fs::write(state_file(), text);
}

fn remember_working(r: Renderer) {
    if r == Renderer::OpenGl {
        let _ = std::fs::remove_file(state_file());
    } else {
        write_state("use", r);
    }
}

// ---------- log file ----------

/// Next to the settings, or in the temp folder when that is not writable.
fn open_log() -> Option<(PathBuf, std::fs::File)> {
    [Settings::dir(), std::env::temp_dir()]
        .into_iter()
        .find_map(|dir| {
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join("mthreads.log");
            if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_LOG) {
                let _ = std::fs::remove_file(&path);
            }
            let file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .ok()?;
            Some((path, file))
        })
}

/// Append a line to the log. Never fails: logging must not stop the app.
fn log(line: &str) {
    if let Some((_, mut f)) = open_log() {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(f, "{now}  {line}");
    }
}

/// Log every panic, including those on worker threads, then print it as usual.
fn log_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log(&format!("PANIC {info}"));
        default(info);
    }));
}

fn panic_text(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<String>()
        .cloned()
        .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_else(|| "unknown error".into())
}

// ---------- telling the user ----------

/// A plain system message box: it has to work when no graphics backend does.
#[cfg(windows)]
fn show_error(text: &str) {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(wnd: *mut c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    const MB_ICONERROR: u32 = 0x10;
    const MB_SETFOREGROUND: u32 = 0x1_0000;
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() };
    let (text, title) = (wide(text), wide("mThreads"));
    // SAFETY: both strings are NUL-terminated and outlive the call; a null owner is allowed.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_ICONERROR | MB_SETFOREGROUND,
        );
    }
}

/// A system alert through AppleScript: an app started from Finder has no terminal to print to.
#[cfg(target_os = "macos")]
fn show_error(text: &str) {
    let quoted = text.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!("display alert \"mThreads\" message \"{quoted}\" as critical");
    let _ = std::process::Command::new("osascript")
        .arg("-e")
        .arg(script)
        .status();
}

#[cfg(all(not(windows), not(target_os = "macos")))]
fn show_error(_text: &str) {} // already printed to the terminal

fn report(headline: &str, hint: &str, error: &str) {
    let log_path = open_log().map(|(p, _)| p.display().to_string());
    let short: String = error.chars().take(400).collect();
    let mut text = format!("{headline}\n\n{hint}\n\nError: {short}");
    if let Some(p) = log_path {
        text.push_str(&format!("\n\nDetails were saved to:\n{p}"));
    }
    text.push_str(&format!("\n\nPlease report this at:\n{ISSUES}"));
    eprintln!("{text}");
    show_error(&text);
}

// ---------- running ----------

#[cfg(windows)]
fn select_backend(options: &mut eframe::NativeOptions, r: Renderer) {
    use eframe::{egui_wgpu, wgpu};
    if r == Renderer::OpenGl {
        options.renderer = eframe::Renderer::Glow;
        return;
    }
    options.renderer = eframe::Renderer::Wgpu;
    let mut setup = egui_wgpu::WgpuSetupCreateNew::default();
    setup.instance_descriptor.backends = wgpu::Backends::DX12;
    setup.power_preference = wgpu::PowerPreference::LowPower;
    if r == Renderer::Software {
        setup.native_adapter_selector = Some(Arc::new(|adapters, _surface| {
            adapters
                .iter()
                .find(|a| a.get_info().device_type == wgpu::DeviceType::Cpu)
                .cloned()
                .ok_or_else(|| "no software DirectX adapter".to_string())
        }));
    }
    options.wgpu_options.wgpu_setup = setup.into();
}

#[cfg(not(windows))]
fn select_backend(_options: &mut eframe::NativeOptions, _r: Renderer) {}

/// Graphics card and driver, for the log.
fn describe_gpu(cc: &eframe::CreationContext<'_>) -> String {
    #[cfg(windows)]
    if let Some(rs) = &cc.wgpu_render_state {
        let i = rs.adapter.get_info();
        return format!("{} ({:?}, {:?})", i.name, i.device_type, i.backend);
    }
    if let Some(gl) = &cc.gl {
        use eframe::glow::{self, HasContext as _};
        // SAFETY: eframe has made this context current on this thread.
        return unsafe {
            format!(
                "{}, OpenGL {}",
                gl.get_parameter_string(glow::RENDERER),
                gl.get_parameter_string(glow::VERSION)
            )
        };
    }
    "unknown GPU".into()
}

/// Continue in a new process with the next backend.
fn relaunch(r: Renderer) -> std::io::Result<()> {
    std::process::Command::new(std::env::current_exe()?)
        .args(std::env::args_os().skip(1))
        .env(ENV_RENDERER, r.id())
        .spawn()
        .map(|_| ())
}

/// On Linux the file dialogs talk to the desktop portal over D-Bus (rfd -> ashpd -> zbus), and
/// ashpd always builds zbus for Tokio, so a Tokio runtime must be current on the thread that
/// opens a dialog, or it panics (#28). One small runtime, entered for the life of the UI thread,
/// covers every dialog. rfd blocks that thread while a dialog is open, so the runtime needs a
/// worker thread of its own to keep D-Bus going.
#[cfg(all(unix, not(target_os = "macos")))]
fn enter_dialog_runtime() -> Option<tokio::runtime::EnterGuard<'static>> {
    static RUNTIME: std::sync::OnceLock<Option<tokio::runtime::Runtime>> =
        std::sync::OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .thread_name("file-dialogs")
                .enable_all()
                .build()
                .map_err(|e| log(&format!("no runtime for file dialogs: {e}")))
                .ok()
        })
        .as_ref()
        .map(|rt| rt.enter())
}

/// Open the main window and run until it is closed.
pub fn run(mut options: eframe::NativeOptions, demo_dir: Option<PathBuf>) -> ExitCode {
    log_panics();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _dialogs = enter_dialog_runtime();
    let renderer = std::env::var(ENV_RENDERER)
        .ok()
        .and_then(|v| Renderer::parse(&v))
        .unwrap_or_else(|| {
            first_renderer(&std::fs::read_to_string(state_file()).unwrap_or_default())
        });
    log(&format!(
        "mThreads {} on {} {}: starting with {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        renderer.id()
    ));
    if cfg!(windows) {
        write_state("trying", renderer);
    }
    select_backend(&mut options, renderer);

    // set once the first frame is on screen
    let started = Arc::new(AtomicBool::new(false));
    let flag = started.clone();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        eframe::run_native(
            "mThreads",
            options,
            Box::new(move |cc| {
                log(&format!("graphics: {}", describe_gpu(cc)));
                watch_first_frame(&cc.egui_ctx, renderer, flag);
                Ok(Box::new(App::new(cc, demo_dir)))
            }),
        )
    }));
    let error = match result {
        Ok(Ok(())) => return ExitCode::SUCCESS,
        Ok(Err(e)) => e.to_string(),
        Err(p) => panic_text(p.as_ref()),
    };

    if started.load(Ordering::SeqCst) {
        log(&format!("stopped by an error: {error}"));
        report(
            "mThreads ran into a problem and had to close.",
            "Work saved before this is safe.",
            &error,
        );
        return ExitCode::FAILURE;
    }
    log(&format!("{} failed: {error}", renderer.id()));
    if let Some(next) = renderer.next() {
        match relaunch(next) {
            Ok(()) => return ExitCode::SUCCESS,
            Err(e) => log(&format!("could not restart with {}: {e}", next.id())),
        }
    }
    // nothing worked: start from the top next time, e.g. after a driver update
    let _ = std::fs::remove_file(state_file());
    report("mThreads could not start.", &start_hint(&error), &error);
    ExitCode::FAILURE
}

/// What to tell the user when no window could be opened. A missing system library
/// (common on minimal Linux installs) is not a driver problem, so name it.
fn start_hint(error: &str) -> String {
    let lib = error
        .split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '`' | ':' | ','))
        .find(|w| w.starts_with("lib") && w.contains(".so"))
        .map(|w| w.trim_end_matches('.').to_string());
    if let Some(lib) = lib {
        let pkg = match lib.split(".so").next().unwrap_or("") {
            "libxkbcommon-x11" => " (Debian/Ubuntu: libxkbcommon-x11-0, Fedora: libxkbcommon-x11)",
            "libxkbcommon" => " (Debian/Ubuntu: libxkbcommon0, Fedora: libxkbcommon)",
            "libwayland-client" => {
                " (Debian/Ubuntu: libwayland-client0, Fedora: libwayland-client)"
            }
            "libGL" | "libEGL" => {
                " (Debian/Ubuntu: libgl1 and libegl1, Fedora: mesa-libGL and mesa-libEGL)"
            }
            "libX11" | "libX11-xcb" => {
                " (Debian/Ubuntu: libx11-6 and libx11-xcb1, Fedora: libX11-xcb)"
            }
            "libXcursor" | "libXrandr" | "libXi" => {
                " (Debian/Ubuntu: libxcursor1, libxrandr2 and libxi6)"
            }
            _ => "",
        };
        return format!(
            "A system library it needs is missing: {lib}. Install it with your package manager{pkg}, then start mThreads again."
        );
    }
    "It could not open a window with your graphics setup. Updating the graphics driver usually fixes this.".to_string()
}

/// The second pass only begins after the first frame was drawn without an error.
fn watch_first_frame(ctx: &egui::Context, renderer: Renderer, started: Arc<AtomicBool>) {
    ctx.on_begin_pass(
        "startup",
        Arc::new(move |ctx| {
            if started.load(Ordering::Relaxed) {
                return;
            }
            if ctx.cumulative_pass_nr() == 0 {
                ctx.request_repaint();
                return;
            }
            started.store(true, Ordering::SeqCst);
            remember_working(renderer);
            log(&format!("started with {}", renderer.id()));
        }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(mode: &str, r: &str) -> String {
        format!("{} {mode} {r}\n", env!("CARGO_PKG_VERSION"))
    }

    #[test]
    fn starts_with_opengl_without_usable_state() {
        for s in ["", "garbage", "0.0.1 use directx"] {
            assert_eq!(first_renderer(s), Renderer::OpenGl, "{s:?}");
        }
        assert_eq!(first_renderer(&state("use", "nope")), Renderer::OpenGl);
        assert_eq!(first_renderer(&state("huh", "opengl")), Renderer::OpenGl);
    }

    #[cfg(windows)]
    #[test]
    fn skips_the_renderer_that_crashed() {
        assert_eq!(
            first_renderer(&state("trying", "opengl")),
            Renderer::DirectX
        );
        assert_eq!(
            first_renderer(&state("trying", "directx")),
            Renderer::Software
        );
        assert_eq!(
            first_renderer(&state("trying", "software")),
            Renderer::Software
        );
        assert_eq!(first_renderer(&state("use", "directx")), Renderer::DirectX);
    }

    #[cfg(windows)]
    #[test]
    fn fallback_order_ends() {
        let mut order = vec![Renderer::OpenGl];
        while let Some(r) = order.last().unwrap().next() {
            order.push(r);
        }
        assert_eq!(order, Renderer::ALL);
    }

    /// Opening a file dialog on Linux must not panic (#28). It runs only in CI, where there is
    /// no desktop portal: there the dialog returns at once, while on a desktop it would open.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn file_dialog_does_not_panic() {
        if std::env::var_os("CI").is_none() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _dialogs = enter_dialog_runtime();
            let picked = rfd::FileDialog::new().pick_file();
            let _ = tx.send(picked);
        });
        match rx.recv_timeout(std::time::Duration::from_secs(30)) {
            Ok(_) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                panic!("the file dialog panicked (see the thread's message above)")
            }
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn only_opengl_elsewhere() {
        assert_eq!(Renderer::parse("directx"), None);
        assert_eq!(Renderer::OpenGl.next(), None);
    }

    #[test]
    fn missing_library_is_named() {
        let h = start_hint("Library libxkbcommon-x11.so could not be loaded.");
        assert!(
            h.contains("libxkbcommon-x11.so") && h.contains("libxkbcommon-x11-0"),
            "{h}"
        );
        assert!(start_hint("NoGlutinConfigs").contains("graphics driver"));
    }
}
