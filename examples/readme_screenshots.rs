//! Capture documentation using a local, licensed three-image board on a disposable display.
//! Normal application behavior and the user's library are not changed.
use stillotter::{app::Studio, commands::Editor, persistence};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return Err(
            "Use an isolated X11 display: hidden windows are not guaranteed on Wayland".into(),
        );
    }
    let path = std::env::args_os()
        .nth(1)
        .ok_or("Usage: readme_screenshots <local-board.moodboard>")?;
    let mut board = persistence::read_board(std::path::Path::new(&path))?;
    if board.images.len() != 3 {
        return Err("The documentation scene requires exactly three references".into());
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("StillOtter · Mood boards")
            .with_inner_size([1440., 900.])
            .with_visible(false)
            .with_active(false),
        renderer: stillotter::rendering::renderer(std::env::args().skip(2))?,
        wgpu_options: stillotter::rendering::configuration(),
        ..Default::default()
    };
    eframe::run_native(
        "StillOtter",
        options,
        Box::new(move |cc| {
            stillotter::rendering::report(cc);
            let mut studio = Studio::new(cc, true);
            // Retain the existing smoke scene's selection while replacing its generated artwork.
            for (reference, generated) in board
                .images
                .iter_mut()
                .zip(&studio.editor.as_ref().unwrap().board.images)
            {
                reference.id = generated.id.clone();
            }
            studio.editor = Some(Editor::new(board));
            Ok(Box::new(studio))
        }),
    )?;
    Ok(())
}
