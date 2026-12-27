//! Compact viewport tools and empty-state composition.
use super::*;
impl Studio {
    pub(super) fn status_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if self.busy {
                ui.spinner();
            } else {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(6.), Sense::hover());
                ui.painter().circle_filled(
                    r.center(),
                    3.,
                    if self.editor.as_ref().is_some_and(|e| e.dirty) {
                        design::ACCENT
                    } else {
                        design::SUCCESS
                    },
                );
            }
            ui.label(
                egui::RichText::new(&self.status)
                    .small()
                    .color(design::MUTED),
            );
            if self.editor.as_ref().is_some_and(|e| e.dirty)
                && ui
                    .add_enabled(
                        !self.busy && self.saving.is_none(),
                        egui::Button::new("Save locally").small().frame(false),
                    )
                    .clicked()
            {
                self.save();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(egui::Button::new("Controls & help").small().frame(false))
                    .clicked()
                {
                    self.help = true;
                }
            });
        });
    }
    pub(super) fn workspace_tools(&mut self, ui: &mut egui::Ui) {
        let count = self.editor.as_ref().map_or(0, |e| e.board.images.len());
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(12, 7))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let name = self
                        .editor
                        .as_ref()
                        .map(|e| e.board.name.as_str())
                        .unwrap_or("Untitled board");
                    ui.allocate_ui_with_layout(
                        Vec2::new(ui.available_width().min(180.), 24.),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(egui::RichText::new(name).size(12.).strong())
                                    .truncate(),
                            );
                        },
                    );
                    ui.label(
                        egui::RichText::new(format!("{count} references"))
                            .small()
                            .color(design::MUTED),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            self.editor.as_ref().is_some_and(|e| e.can_undo()),
                            egui::Button::new("Undo").frame(false),
                        )
                        .on_hover_text(crate::platform::shortcut("Z"))
                        .clicked()
                    {
                        self.commit_filters();
                        if let Some(e) = &mut self.editor {
                            e.undo();
                        }
                        self.last_edit = Instant::now();
                    }
                    if ui
                        .add_enabled(
                            self.editor.as_ref().is_some_and(|e| e.can_redo()),
                            egui::Button::new("Redo").frame(false),
                        )
                        .on_hover_text(crate::platform::shortcut("Shift+Z"))
                        .clicked()
                    {
                        if let Some(e) = &mut self.editor {
                            e.redo();
                        }
                        self.last_edit = Instant::now();
                    }
                    ui.separator();
                    let locked = self.editor.as_ref().map_or(0, |e| {
                        e.board.images.iter().filter(|i| i.locked).count()
                    });
                    if ui.add_enabled(!self.arranging && !self.busy && count > 1 && locked < count,
                        egui::Button::new(if self.arranging { "Arranging…" } else { "Auto arrange" }).frame(false))
                        .on_hover_text("Pack unlocked images beside locked images, accounting for cutouts, transparency and rotation. Undo restores the layout.").clicked() {
                        self.auto_arrange();
                    }
                    for (label, lock, enabled, hint) in [
                        ("Lock all", true, locked < count, "Lock current images in place. New images stay movable."),
                        ("Unlock all", false, locked > 0, "Allow moving, resizing and rotating every image on this board."),
                    ] {
                        if ui.add_enabled(enabled && !self.busy, egui::Button::new(label).frame(false))
                            .on_hover_text(hint).clicked() {
                            self.commit_filters();
                            self.draft = None;
                            self.drag = None;
                            self.edit(Edit::SetAllLocked(lock));
                        }
                    }
                    if design::quiet(ui, "Paste image")
                        .on_hover_text(format!(
                            "{} · paste a screenshot or copied raster image",
                            crate::platform::shortcut("V")
                        ))
                        .clicked()
                    {
                        self.paste();
                    }
                    if ui
                        .add_enabled(
                            self.editor
                                .as_ref()
                                .is_some_and(|e| !e.board.images.is_empty()),
                            egui::Button::new("Focus view").frame(false),
                        )
                        .on_hover_text("F · images only; Esc returns to editing")
                        .clicked()
                    {
                        self.toggle_focus();
                    }
                });
            });
    }
    pub(super) fn zoom_overlay(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let r = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.bottom() - 30.),
            Vec2::new(230., 38.),
        );
        let mut overlay = ui.new_child(egui::UiBuilder::new().id_salt("zoom-controls").max_rect(r));
        design::group().show(&mut overlay, |ui| {
            ui.horizontal(|ui| {
                if design::quiet(ui, "−")
                    .on_hover_text("Zoom out (-)")
                    .clicked()
                {
                    self.zoom(1. / 1.2);
                }
                if ui
                    .add_sized(
                        [49., 26.],
                        egui::Button::new(format!("{:.0}%", self.view.zoom * 100.)).frame(false),
                    )
                    .on_hover_text("Reset to 100%")
                    .clicked()
                {
                    self.zoom(1. / self.view.zoom);
                }
                if design::quiet(ui, "+")
                    .on_hover_text("Zoom in (+)")
                    .clicked()
                {
                    self.zoom(1.2);
                }
                ui.separator();
                if design::quiet(ui, "Fit board")
                    .on_hover_text("0 · fit all references")
                    .clicked()
                {
                    self.fit_next = true;
                }
            });
        });
    }
    pub(super) fn empty_canvas(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let width = (rect.width() - 32.).min(360.);
        let r = Rect::from_center_size(rect.center(), Vec2::new(width, 205.));
        let mut empty = ui.new_child(egui::UiBuilder::new().id_salt("empty-board").max_rect(r));
        empty.vertical_centered(|ui| {
            design::eyebrow(ui, "A PLACE FOR REFERENCES");
            ui.add_space(12.);
            ui.label(
                egui::RichText::new("Start with something inspiring.")
                    .size(if width < 310. { 20. } else { 23. })
                    .color(design::TEXT),
            );
            ui.add_space(7.);
            ui.label(
                egui::RichText::new(
                    "Gather images, find connections,\nand make the space your own.",
                )
                .color(design::MUTED),
            );
            ui.add_space(18.);
            if design::primary(ui, "Add images…").clicked() {
                self.choose(Kind::Images);
            }
            ui.add_space(4.);
            if design::quiet(ui, "or paste an image")
                .on_hover_text(crate::platform::shortcut("V"))
                .clicked()
            {
                self.paste();
            }
            ui.add_space(12.);
            ui.label(
                egui::RichText::new("Originals intact. Your library stays local.")
                    .small()
                    .color(design::MUTED),
            );
        });
    }
}
