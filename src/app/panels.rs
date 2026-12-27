use super::*;
impl Studio {
    pub(super) fn header_ui(&mut self, ui: &mut egui::Ui) {
        if self.busy || self.quit_after_save {
            ui.disable();
        }
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("StillOtter")
                    .size(20.)
                    .color(design::ACCENT),
            );
            ui.add_space(7.);
            if design::toggle(ui, "Boards", self.library_open).clicked() {
                self.commit_filters();
                self.library_open = !self.library_open;
            }
            ui.menu_button("Board", |ui| {
                ui.set_min_width(175.);
                if ui.button("New board…").clicked() {
                    self.name_dialog = Some(false);
                    self.name_text = "Untitled board".into();
                    ui.close();
                }
                if ui.button("Import board…").clicked() {
                    self.choose(Kind::Import);
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(self.editor.is_some(), egui::Button::new("Rename board…"))
                    .clicked()
                {
                    self.name_text = self.editor.as_ref().unwrap().board.name.clone();
                    self.name_dialog = Some(true);
                    ui.close();
                }
                if ui
                    .add_enabled(self.editor.is_some(), egui::Button::new("Close board"))
                    .clicked()
                {
                    self.action(Action::Close);
                    ui.close();
                }
            });
            if ui.available_width() > 490. {
                ui.add_space(12.);
                ui.label(
                    egui::RichText::new("YOUR PRIVATE REFERENCE STUDIO")
                        .size(10.)
                        .color(design::MUTED),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if design::primary(ui, "Add images…")
                    .on_hover_text("Open one or more image references")
                    .clicked()
                {
                    self.choose(Kind::Images);
                }
                if ui
                    .add_enabled(
                        self.editor.is_some(),
                        egui::Button::new("Save file…").frame(false),
                    )
                    .on_hover_text(format!(
                        "{} · portable board with embedded originals",
                        crate::platform::shortcut("S")
                    ))
                    .clicked()
                {
                    self.commit_filters();
                    self.choose(Kind::Export);
                }
            });
        });
    }
    pub(super) fn library_ui(&mut self, ui: &mut egui::Ui) {
        let frame =
            egui::Frame::new().inner_margin(egui::Margin::same(if ui.available_width() < 700. {
                20
            } else {
                32
            }));
        frame.show(ui, |ui| {
            design::eyebrow(ui, "THE COLLECTION");
            ui.add_space(5.);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Your boards").size(28.));
                ui.add_space(12.);
                if ui
                    .add_enabled(!self.busy, egui::Button::new("New board…"))
                    .clicked()
                {
                    self.name_dialog = Some(false);
                    self.name_text = "Untitled board".into();
                }
                if self.undo_delete.is_some()
                    && ui
                        .add_enabled(!self.busy, egui::Button::new("Undo delete"))
                        .clicked()
                {
                    self.restore_delete();
                }
                if self.editor.is_some() && design::quiet(ui, "Return to open board").clicked() {
                    self.library_open = false;
                }
            });
            ui.label(
                egui::RichText::new("A place for everything that catches your eye.")
                    .color(design::MUTED),
            );
            ui.add_space(24.);
            let entries = self
                .library
                .as_ref()
                .map(|l| l.entries.clone())
                .unwrap_or_default();
            if entries.is_empty() {
                design::group()
                    .inner_margin(egui::Margin::same(24))
                    .show(ui, |ui| {
                        ui.heading("A fresh place to begin");
                        ui.add_space(5.);
                        ui.label(
                            egui::RichText::new(
                                "Create a board for a project, a material, or a passing idea.",
                            )
                            .color(design::MUTED),
                        );
                        ui.add_space(12.);
                        if design::primary(ui, "Create your first board").clicked() {
                            self.name_dialog = Some(false);
                            self.name_text = "Untitled board".into();
                        }
                    });
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                let columns = (ui.available_width() / 220.).floor().max(1.) as usize;
                let width = ((ui.available_width() - (columns - 1) as f32 * 16.) / columns as f32)
                    .min(260.);
                egui::Grid::new("board-cards")
                    .spacing([16., 18.])
                    .num_columns(columns)
                    .show(ui, |ui| {
                        for (n, entry) in entries.iter().enumerate() {
                            if !self.previews.contains_key(&entry.id) {
                                if let Ok(img) = image::open(&entry.preview) {
                                    let img = img.to_rgba8();
                                    let t = ui.ctx().load_texture(
                                        format!("preview-{}", entry.id),
                                        egui::ColorImage::from_rgba_unmultiplied(
                                            [img.width() as usize, img.height() as usize],
                                            &img,
                                        ),
                                        TextureOptions::LINEAR,
                                    );
                                    self.previews.insert(entry.id.clone(), t);
                                }
                            }
                            let active =
                                self.editor.as_ref().is_some_and(|e| e.board.id == entry.id);
                            let mut open_clicked = false;
                            let mut delete_clicked = false;
                            let card = egui::Frame::new()
                                .fill(design::PANEL)
                                .stroke(Stroke::new(
                                    1.,
                                    if active { design::ACCENT } else { design::LINE },
                                ))
                                .corner_radius(10)
                                .inner_margin(10)
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(width - 22.);
                                        if let Some(t) = self.previews.get(&entry.id) {
                                            open_clicked |= ui
                                                .add(
                                                    egui::Image::new((
                                                        t.id(),
                                                        Vec2::new(width - 22., (width - 22.) / 1.6),
                                                    ))
                                                    .corner_radius(5)
                                                    .sense(Sense::click()),
                                                )
                                                .clicked();
                                        } else {
                                            let (r, _) = ui.allocate_exact_size(
                                                Vec2::new(width - 22., (width - 22.) / 1.6),
                                                Sense::hover(),
                                            );
                                            ui.painter().rect_filled(r, 5, design::CANVAS);
                                        }
                                        ui.add_space(5.);
                                        open_clicked |= ui
                                            .add(
                                                egui::Label::new(
                                                    egui::RichText::new(&entry.name).strong(),
                                                )
                                                .truncate()
                                                .sense(Sense::click()),
                                            )
                                            .clicked();
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{} references",
                                                    entry.count
                                                ))
                                                .small()
                                                .color(design::MUTED),
                                            );
                                            if active {
                                                ui.label(
                                                    egui::RichText::new("OPEN")
                                                        .size(9.)
                                                        .strong()
                                                        .color(design::ACCENT),
                                                );
                                            }
                                        });
                                        delete_clicked = ui
                                            .add_enabled(
                                                !self.busy,
                                                egui::Button::new(
                                                    egui::RichText::new("Delete board")
                                                        .small()
                                                        .color(Color32::from_rgb(199, 151, 140)),
                                                )
                                                .frame(false),
                                            )
                                            .clicked();
                                    });
                                });
                            if delete_clicked {
                                self.delete_target = Some(entry.clone());
                            }
                            let response = card.response.on_hover_text(format!(
                                "Open {} from its preview or title",
                                entry.name
                            ));
                            if response.hovered() {
                                ui.painter().rect_stroke(
                                    response.rect,
                                    10,
                                    Stroke::new(1., design::ACCENT),
                                    egui::StrokeKind::Inside,
                                );
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if open_clicked && !delete_clicked {
                                self.action(Action::Open(entry.path.clone()));
                            }
                            if (n + 1) % columns == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
            ui.add_space(24.);
            ui.label(
                egui::RichText::new(
                    "LOCAL BY DESIGN   ·   Export a board file to keep a portable backup.",
                )
                .size(10.)
                .color(design::MUTED),
            );
        });
    }
    pub(super) fn inspector(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 5.;
        ui.spacing_mut().interact_size.y = 20.;
        if self.busy || self.quit_after_save {
            ui.disable();
        }
        ui.add_space(4.);
        design::eyebrow(ui, "IMAGE STUDIO");
        ui.add_space(10.);
        let Some(i) = self.selected_image() else {
            ui.label(egui::RichText::new("Find the right arrangement.").size(18.));
            ui.add_space(12.);
            ui.label(
                egui::RichText::new("Select a reference to refine its shape and colour.")
                    .color(design::MUTED),
            );
            for (title, body) in [
                (
                    "Arrange",
                    "Drag to move. Corners resize; the upper handle rotates.",
                ),
                ("Shape", "Keep what matters with a reversible lasso cutout."),
                (
                    "Explore",
                    "Adjust colour and tone without changing your original.",
                ),
            ] {
                design::section(ui, title);
                ui.label(egui::RichText::new(body).size(12.).color(design::MUTED));
            }
            return;
        };
        ui.add(egui::Label::new(egui::RichText::new(&i.name).strong()).truncate())
            .on_hover_text(&i.name);
        ui.label(
            egui::RichText::new(format!("{:.0} × {:.0} on board", i.size.x, i.size.y))
                .small()
                .color(design::MUTED),
        );
        let mut locked = i.locked;
        if ui
            .checkbox(&mut locked, "Lock position")
            .on_hover_text("Prevent moving, rotating and resizing. Drag to pan, scroll to zoom.")
            .changed()
        {
            self.commit_filters();
            self.draft = None;
            self.drag = None;
            self.edit(Edit::SetLocked {
                id: i.id.clone(),
                locked,
            });
        }
        design::section(ui, "SHAPE");
        ui.horizontal(|ui| {
            if design::toggle(ui, "Draw lasso", self.lasso).clicked() {
                self.commit_filters();
                self.lasso = !self.lasso;
                self.draft = None;
                self.drag = None;
            }
            if design::quiet(ui, "Reset cutout").clicked() {
                self.edit(Edit::Clip {
                    id: i.id.clone(),
                    points: None,
                });
            }
        });
        ui.label(
            egui::RichText::new(if self.lasso {
                "Trace the area to keep. Release to close; Esc cancels."
            } else {
                "A cutout you can always change."
            })
            .small()
            .color(if self.lasso {
                design::ACCENT
            } else {
                design::MUTED
            }),
        );
        ui.add_space(5.);
        ui.horizontal(|ui| {
            if locked {
                ui.disable();
            }
            ui.label("Rotation");
            let mut angle = i.angle.to_degrees();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if design::reset(ui, i.angle != 0., "Reset rotation to 0°").clicked() {
                    self.commit_filters();
                    self.edit(Edit::Transform {
                        id: i.id.clone(),
                        center: i.center,
                        size: i.size,
                        angle: 0.,
                    });
                    angle = 0.;
                }
                if ui
                    .add(
                        egui::DragValue::new(&mut angle)
                            .suffix("°")
                            .speed(1.)
                            .range(-36000. ..=36000.),
                    )
                    .changed()
                {
                    self.edit(Edit::Transform {
                        id: i.id.clone(),
                        center: i.center,
                        size: i.size,
                        angle: angle.to_radians(),
                    });
                }
            });
        });
        design::section(ui, "LAYER ORDER");
        ui.horizontal(|ui| {
            if ui.button("Send back").clicked() {
                self.edit(Edit::Back(i.id.clone()));
            }
            if ui.button("Bring front").clicked() {
                self.edit(Edit::Front(i.id.clone()));
            }
        });
        design::section(ui, "COLOUR & TONE");
        let mut f = self.filter_draft.unwrap_or(i.filters);
        let mut changed = false;
        let mut commit = false;
        let defaults = Filters::default();
        for (label, value, range, unit, multiplier, default) in [
            (
                "Black & white",
                &mut f.grayscale,
                0. ..=1.,
                "%",
                100.,
                defaults.grayscale,
            ),
            ("Hue", &mut f.hue, -180. ..=180., "°", 1., defaults.hue),
            (
                "Saturation",
                &mut f.saturation,
                0. ..=2.,
                "%",
                100.,
                defaults.saturation,
            ),
            (
                "Contrast",
                &mut f.contrast,
                0. ..=2.,
                "%",
                100.,
                defaults.contrast,
            ),
            (
                "Brightness",
                &mut f.brightness,
                0. ..=2.,
                "%",
                100.,
                defaults.brightness,
            ),
        ] {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(label).size(12.));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if design::reset(
                        ui,
                        *value != default,
                        &format!("Reset {label} to {:.0}{unit}", default * multiplier),
                    )
                    .clicked()
                    {
                        *value = default;
                        changed = true;
                        commit = true;
                    }
                    ui.label(
                        egui::RichText::new(format!("{:.0}{unit}", *value * multiplier))
                            .size(11.)
                            .color(design::ACCENT),
                    );
                });
            });
            ui.spacing_mut().slider_width = ui.available_width();
            let r = ui
                .add(egui::Slider::new(value, range).show_value(false))
                .on_hover_text(label);
            changed |= r.changed();
            commit |= r.drag_stopped() || (r.changed() && !r.dragged());
            ui.add_space(2.);
        }
        if changed {
            self.filter_draft = Some(f);
        }
        if commit {
            self.commit_filters();
        }
        if design::quiet(ui, "Reset all filters").clicked() {
            self.filter_draft = None;
            self.edit(Edit::Filters {
                id: i.id.clone(),
                value: Filters::default(),
            });
        }
        design::section(ui, "REFERENCE");
        if ui
            .add(
                egui::Button::new(
                    egui::RichText::new("Remove image").color(Color32::from_rgb(199, 151, 140)),
                )
                .frame(false),
            )
            .clicked()
        {
            self.edit(Edit::Remove(i.id));
            self.set_selection(None);
        }
        ui.label(
            egui::RichText::new("Your original image stays intact.")
                .small()
                .color(design::MUTED),
        );
    }
    pub(super) fn dialog_ui(&mut self, ctx: &egui::Context) {
        if self.quit_after_save {
            return;
        }
        if let Some(entry) = self.delete_target.clone() {
            let response=egui::Modal::new(egui::Id::new("delete-board-confirmation")).show(ctx,|ui|{
                ui.set_max_width(360.);ui.heading("Delete this board?");ui.add_space(8.);
                ui.label(egui::RichText::new(&entry.name).strong());
                ui.label("The board will move to local trash. Your source images and exported files stay unchanged. You can use Undo delete afterward.");ui.add_space(10.);
                ui.horizontal(|ui|{let cancel=ui.button("Cancel").clicked();let confirm=ui.add(egui::Button::new("Delete board").fill(Color32::from_rgb(80,52,43))).clicked();(cancel,confirm)}).inner
            });
            if response.inner.1 {
                self.delete_target = None;
                self.action(Action::Delete(entry));
            } else if response.inner.0 || response.should_close() {
                self.delete_target = None;
            }
        }
        if let Some(rename) = self.name_dialog {
            let mut done = false;
            let mut cancel = false;
            egui::Window::new(if rename { "Rename board" } else { "New board" })
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Board name");
                    let r = ui.text_edit_singleline(&mut self.name_text);
                    if !r.has_focus() && ui.memory(|m| m.focused().is_none()) {
                        r.request_focus();
                    }
                    ui.horizontal(|ui| {
                        done = ui
                            .button(if rename { "Rename" } else { "Create board" })
                            .clicked()
                            || ui.input(|i| i.key_pressed(Key::Enter));
                        cancel = ui.button("Cancel").clicked()
                            || ui.input(|i| i.key_pressed(Key::Escape));
                    });
                });
            if cancel {
                self.name_dialog = None
            }
            if done {
                let name = self.name_text.trim().to_string();
                if name.is_empty() || name.len() > 500 {
                    self.fail("Choose a name between 1 and 500 bytes.".into())
                } else {
                    self.name_dialog = None;
                    if rename {
                        self.edit(Edit::Rename(name))
                    } else {
                        self.action(Action::New(name))
                    }
                }
            }
        }
        if let Some(e) = self.error.clone() {
            egui::Window::new("Please check")
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_max_width(550.);
                    ui.label(e);
                    if ui.button("Dismiss").clicked() {
                        self.error = None;
                    }
                });
        }
        egui::Window::new("Controls & keeping your boards").open(&mut self.help).default_width(490.).show(ctx,|ui|{ui.heading("Arrange your references");ui.label("Open PNG, JPEG, WebP, GIF or BMP images with Images, or paste a copied image with Paste image or the paste shortcut (Cmd+V on Mac, Ctrl+V elsewhere). Native Wayland file drops are unavailable; use Add images on Wayland. Drag to move; corner handles resize; the round handle rotates. Lock position freezes movement, rotation and size. Lock all affects current images only. New images start unlocked. Unlock all restores movement across the board. Drag a locked image to pan. Auto arrange moves only unlocked images. Send back / Bring front changes stacking.");ui.label("Draw lasso: trace around the visible part to keep, then release. The cutout stays attached through rotation and scale. Draw again to replace; Reset cutout restores the original.");ui.separator();ui.label("Focus view (F) hides all chrome, the grid and editing handles. F or Esc returns; double-click / double-tap also exits. Focus mode pans instead of editing images.

Space + drag / middle drag: pan. Wheel: zoom at pointer. Shift + wheel: pan. Touchscreen pan/pinch handlers are implemented, but not tested on physical hardware. Linux trackpad pinch is not delivered by this window backend; use Ctrl+wheel or the visible zoom controls.");ui.label("+ / − zoom · 0 fit · Arrow keys move selection (Shift = 10 px), or pan with a locked image or no selection · Delete remove · Cmd/Ctrl+Z undo · Cmd/Ctrl+Shift+Z redo · Esc cancel / deselect · Cmd/Ctrl+S Save file.");ui.separator();ui.label("Changes autosave quietly after a 30-second pause, without disabling editing. Switching boards waits for a successful local save. Save file creates a portable .moodboard with original images embedded; exports never overwrite an existing file. Import always creates a copy.");ui.label("Local library: Linux ~/.local/share/stillroom (or XDG_DATA_HOME); Windows Local AppData/StillOtter; macOS ~/Library/Application Support/StillOtter. STILLROOM_DATA_DIR overrides the location. Keep file backups. No network, accounts, or cloud services. Image data limit: 20 MB each / 64 MB per board, 100 images. Display previews are reduced to 1280 px (768 px on larger boards); originals remain in the portable file.");});
    }
}
