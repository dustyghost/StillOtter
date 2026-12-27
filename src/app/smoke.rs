//! Disposable generated scene for native entry-point verification; never user images.
use super::*;
use std::{io::Cursor, sync::Arc};
impl Studio {
    pub(super) fn seed_smoke_scene(&mut self) {
        let mut board = Board::new("Form studies");
        for n in 0..3 {
            let mut image = image::RgbaImage::new(240, 320);
            for (x, y, pixel) in image.enumerate_pixels_mut() {
                let fx = (x as f32 - 120.) / 80.;
                let fy = (y as f32 - 140.) / 110.;
                let body = fx * fx + fy * fy < 1.;
                let shade = ((1. - fx * fx - fy * fy).max(0.).sqrt() * 100. + 80. - fx * 25.) as u8;
                *pixel = if body {
                    image::Rgba([
                        shade,
                        shade.saturating_sub(18),
                        shade.saturating_sub(35),
                        255,
                    ])
                } else {
                    image::Rgba([38 + (x / 25) as u8, 43 + (y / 30) as u8, 40, 255])
                };
            }
            let mut data = Cursor::new(vec![]);
            image.write_to(&mut data, image::ImageFormat::Png).unwrap();
            board.images.push(Reference {
                id: id(),
                name: format!("Generated form study {}.png", n + 1),
                data: Arc::new(data.into_inner()),
                center: Point::new((n as f32 - 1.) * 280., if n == 1 { -25. } else { 25. }),
                size: Point::new(255., 340.),
                angle: if n == 0 { -0.12 } else { 0.12 },
                locked: false,
                clip: if n == 2 {
                    Some(vec![
                        Point::new(0.2, 0.1),
                        Point::new(0.8, 0.12),
                        Point::new(0.97, 0.7),
                        Point::new(0.7, 0.97),
                        Point::new(0.1, 0.8),
                    ])
                } else {
                    None
                },
                filters: Filters {
                    grayscale: if n == 1 { 1. } else { 0. },
                    hue: if n == 2 { 40. } else { 0. },
                    ..Default::default()
                },
            })
        }
        self.selected = Some(board.images[2].id.clone());
        self.editor = Some(Editor::new(board));
        self.library_open = false;
        self.fit_next = true;
        match std::env::var("STILLOTTER_SMOKE_SCENE").as_deref() {
            Ok("arranged") => {
                let editor = self.editor.as_mut().unwrap();
                for image in &mut editor.board.images {
                    image.clip = Some(vec![
                        Point::new(0.3, 0.2),
                        Point::new(0.7, 0.2),
                        Point::new(0.7, 0.8),
                        Point::new(0.3, 0.8),
                    ]);
                }
                let bounds: Vec<_> = editor
                    .board
                    .images
                    .iter()
                    .map(|image| {
                        (
                            image.id.clone(),
                            imaging::visible_bounds(image).unwrap().unwrap(),
                        )
                    })
                    .collect();
                let layout = crate::arrangement::pack(&bounds, 1.7, 20.).unwrap();
                editor.execute(Edit::Arrange(layout.centers)).unwrap();
                self.selected = None;
            }
            Ok("empty") => {
                self.editor.as_mut().unwrap().board.images.clear();
                self.selected = None;
            }
            Ok("unselected") => self.selected = None,
            Ok("library") | Ok("delete") => self.library_open = true,
            Ok("focus") => self.focus_mode = true,
            _ => {}
        }
        if std::env::var_os("STILLOTTER_SMOKE_FOCUS").is_some() {
            self.focus_mode = true;
        }
    }
    pub(super) fn prepare_smoke_library(&mut self, ctx: &egui::Context) {
        if !self.library_open || self.library.as_ref().is_none_or(|l| !l.entries.is_empty()) {
            return;
        }
        let Some(editor) = &self.editor else { return };
        let mut entries = vec![];
        for (n, name) in ["Form & balance", "Material notes", "Gesture studies"]
            .into_iter()
            .enumerate()
        {
            let mut board = editor.board.clone();
            board.id = if n == 0 {
                editor.board.id.clone()
            } else {
                id()
            };
            board.name = name.into();
            for image in &mut board.images {
                image.filters.hue = n as f32 * 40.;
            }
            let img = imaging::preview(&board);
            let t = ctx.load_texture(
                format!("smoke-preview-{n}"),
                egui::ColorImage::from_rgba_unmultiplied([320, 200], &img),
                TextureOptions::LINEAR,
            );
            self.previews.insert(board.id.clone(), t);
            let root = self.library.as_ref().unwrap().root.clone();
            entries.push(persistence::Entry {
                id: board.id.clone(),
                name: board.name,
                count: board.images.len(),
                updated: board.updated,
                path: root.join(format!("{}.moodboard", board.id)),
                preview: root.join(format!("{}.png", board.id)),
            });
        }
        if std::env::var("STILLOTTER_SMOKE_SCENE").as_deref() == Ok("delete") {
            self.delete_target = entries.first().cloned();
        }
        self.library.as_mut().unwrap().entries = entries;
    }
    pub(super) fn smoke_frame(&mut self, ctx: &egui::Context) {
        if self.frames == 4 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        let shot = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let egui::Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        if let Some(image) = shot {
            if let Some(path) = std::env::var_os("STILLOTTER_SMOKE_SCREENSHOT") {
                let bytes: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                if let Err(e) = image::save_buffer(
                    path,
                    &bytes,
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                ) {
                    eprintln!("STILLOTTER_GUI_SMOKE_FAILED: screenshot write failed: {e}");
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    return;
                }
            }
            println!(
                "STILLOTTER_GUI_SMOKE_OK: native renderer rendered {} frames and captured {}×{} pixels",
                self.frames,
                image.width(),
                image.height()
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if self.frames > 30 {
            eprintln!("STILLOTTER_GUI_SMOKE_FAILED: no framebuffer reply");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}
