#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
use stillroom::app::Studio;
fn main() -> eframe::Result {
    let smoke = std::env::args().any(|a| a == "--smoke-test");
    #[cfg(target_os = "linux")]
    if smoke && std::env::var_os("WAYLAND_DISPLAY").is_some() {
        eprintln!(
            "Hidden smoke testing requires an explicit X11 session: env -u WAYLAND_DISPLAY ./stillotter --smoke-test. Normal launches keep the default backend."
        );
        std::process::exit(2);
    }
    let smoke_size = if smoke {
        std::env::var("STILLROOM_SMOKE_SIZE")
            .ok()
            .and_then(|s| {
                s.split_once('x')
                    .map(|(w, h)| (w.parse::<f32>().ok(), h.parse::<f32>().ok()))
            })
            .and_then(|(w, h)| Some([w?, h?]))
            .filter(|s| (320. ..=2560.).contains(&s[0]) && (300. ..=1600.).contains(&s[1]))
            .unwrap_or([1280., 850.])
    } else {
        [1280., 850.]
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("StillOtter · Mood boards")
            .with_inner_size(smoke_size)
            .with_min_inner_size(if smoke { [320., 300.] } else { [900., 600.] })
            .with_visible(!smoke)
            .with_active(!smoke),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "StillOtter",
        options,
        Box::new(move |cc| Ok(Box::new(Studio::new(cc, smoke)))),
    )
}
