use super::*;
impl Studio {
    pub(super) fn auto_arrange(&mut self) {
        if self.busy || self.arranging {
            return;
        }
        self.commit_filters();
        let Some(editor) = &self.editor else { return };
        if editor.board.images.len() < 2 || editor.board.images.iter().all(|i| i.locked) {
            return;
        }
        let board = editor.board.clone();
        let revision = editor.revision;
        let aspect = (self.canvas_rect.width() / self.canvas_rect.height().max(1.)).clamp(0.3, 4.);
        self.arranging = true;
        self.status = "Arranging visible image areas…".into();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let mut bounds = vec![];
                let mut fixed = vec![];
                for image in &board.images {
                    if let Some(b) = imaging::visible_bounds(image)? {
                        if image.locked {
                            fixed.push(b.translated(image.center));
                        } else {
                            bounds.push((image.id.clone(), b));
                        }
                    }
                }
                let gap = 20.;
                let mut layout = crate::arrangement::pack(&bounds, aspect, gap)?;
                // Keep the packed block clear of all fixed images and fit both groups.
                if let Some(area) = fixed.into_iter().reduce(crate::arrangement::Bounds::union) {
                    let offset = Point::new(
                        area.max.x + gap - layout.bounds.min.x,
                        area.min.y - layout.bounds.min.y,
                    );
                    for (_, center) in &mut layout.centers {
                        center.x += offset.x;
                        center.y += offset.y;
                    }
                    layout.bounds = area.union(layout.bounds.translated(offset));
                }
                Ok(layout)
            })();
            let _ = tx.send(Message::Arranged {
                id: board.id,
                revision,
                result,
            });
        });
    }

    pub(super) fn choose(&mut self, kind: Kind) {
        if self.busy {
            return;
        }
        self.busy = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Message::Choice(kind, dialogs::choose(kind)));
        });
    }
    pub(super) fn save(&mut self) {
        if self.busy || self.saving.is_some() {
            return;
        }
        let Some(e) = &self.editor else { return };
        if !e.dirty {
            return;
        }
        let Some(lib) = &self.library else {
            self.fail(
                "Local library unavailable. Save a portable board file before closing.".into(),
            );
            self.pending = None;
            self.quit_after_save = false;
            self.last_edit = Instant::now() + Duration::from_secs(30);
            return;
        };
        let root = lib.root.clone();
        let board = e.board.clone();
        let revision = e.revision;
        self.saving = Some((board.id.clone(), revision));
        self.status = "Saving quietly in the background…".into();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let mut lib = Library {
                root,
                entries: vec![],
                warnings: vec![],
            };
            let result = lib.save(&board);
            let _ = tx.send(Message::Saved {
                result,
                id: board.id.clone(),
                revision,
                board,
            });
        });
    }
    pub(super) fn action(&mut self, a: Action) {
        self.commit_filters();
        if self.busy {
            self.fail("Please let the current file operation finish first.".into());
            return;
        }
        if self.saving.is_some() {
            self.pending = Some(a);
            self.status = "Finishing the background save before switching boards…".into();
            return;
        }
        if self
            .editor
            .as_ref()
            .is_some_and(|e| e.dirty && self.backup_revision != Some(e.revision))
        {
            self.pending = Some(a);
            self.save();
            return;
        }
        self.perform(a)
    }
    pub(super) fn perform(&mut self, a: Action) {
        let copy = matches!(&a, Action::Import(_));
        self.textures.clear();
        self.previews.clear();
        match a {
            Action::New(name) => {
                self.editor = Some(Editor::new(Board::new(name)));
                self.editor.as_mut().unwrap().mark_changed();
                self.last_edit = Instant::now();
                self.library_open = false;
                self.fit_next = true;
                self.set_selection(None);
                self.backup_revision = None;
            }
            Action::Close => {
                self.editor = None;
                self.library_open = true;
                self.set_selection(None);
                self.backup_revision = None;
            }
            Action::Delete(entry) => {
                let Some(lib) = &self.library else {
                    self.fail("Local library unavailable".into());
                    return;
                };
                let root = lib.root.clone();
                let tx = self.tx.clone();
                self.busy = true;
                std::thread::spawn(move || {
                    let _ = tx.send(Message::Deleted(crate::trash::move_to_trash(&root, &entry)));
                });
            }
            Action::Open(path) | Action::Import(path) => {
                self.busy = true;
                let tx = self.tx.clone();
                std::thread::spawn(move || {
                    let result = persistence::read_board(&path)
                        .map(|b| if copy { b.imported_copy() } else { b });
                    let _ = tx.send(Message::Loaded(result, copy));
                });
            }
        }
    }
    fn insertion_center(&self) -> Point {
        if self.fit_next || !self.canvas_rect.is_positive() {
            Point::default()
        } else {
            self.view.world(Point::new(
                self.canvas_rect.width() * 0.5,
                self.canvas_rect.height() * 0.5,
            ))
        }
    }
    pub(super) fn paste(&mut self) {
        if self.busy {
            return;
        }
        self.commit_filters();
        if self.editor.is_none() {
            self.perform(Action::New("Untitled board".into()));
        }
        let center = self.insertion_center();
        self.library_open = false;
        self.busy = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let result = crate::clipboard::read(center).map(|i| vec![i]);
            let _ = tx.send(Message::Added(result));
        });
    }
    pub(super) fn add_paths(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        if self.editor.is_none() {
            self.perform(Action::New("Untitled board".into()))
        }
        self.library_open = false;
        let current = &self.editor.as_ref().unwrap().board.images;
        if current.len() + paths.len() > MAX_IMAGES {
            self.fail(
                "A board supports up to 100 images. Split this selection into smaller boards."
                    .into(),
            );
            return;
        }
        let mut total_bytes: usize = current.iter().map(|i| i.data.len()).sum();
        let center = self.insertion_center();
        let tx = self.tx.clone();
        self.busy = true;
        std::thread::spawn(move || {
            let mut out = vec![];
            let mut failure = None;
            for (path, n) in paths.iter().zip(0..) {
                match imaging::from_file(
                    path,
                    Point::new(center.x + n as f32 * 35., center.y + n as f32 * 35.),
                ) {
                    Ok(i) => {
                        total_bytes = total_bytes.saturating_add(i.data.len());
                        if total_bytes > MAX_ASSET_BYTES {
                            failure=Some("Board exceeds 64 MB of original image data. No images from this batch were added.".into());
                            break;
                        }
                        out.push(i);
                    }
                    Err(e) => {
                        failure = Some(format!("{}: {e}", path.display()));
                        break;
                    }
                }
            }
            let _ = tx.send(Message::Added(failure.map_or(Ok(out), Err)));
        });
    }
    pub(super) fn export(&mut self, path: PathBuf) {
        let Some(e) = &self.editor else { return };
        let board = e.board.clone();
        let revision = e.revision;
        let tx = self.tx.clone();
        self.busy = true;
        std::thread::spawn(move || {
            let _ = tx.send(Message::Exported {
                result: persistence::write_board(&path, &board, false),
                revision,
            });
        });
    }
    pub(super) fn restore_delete(&mut self) {
        if self.busy {
            return;
        }
        let Some(receipt) = self.undo_delete.clone() else {
            return;
        };
        self.busy = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Message::Restored(crate::trash::restore(&receipt)));
        });
    }
    fn resume_pending(&mut self, ctx: &egui::Context) {
        if self.busy || self.saving.is_some() {
            return;
        }
        if self.quit_after_save {
            if self
                .editor
                .as_ref()
                .is_some_and(|e| e.dirty && self.backup_revision != Some(e.revision))
            {
                self.save();
            } else {
                self.pending = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        } else if self.pending.is_some() {
            if self
                .editor
                .as_ref()
                .is_some_and(|e| e.dirty && self.backup_revision != Some(e.revision))
            {
                self.save();
            } else if let Some(a) = self.pending.take() {
                self.perform(a);
            }
        }
    }
    pub(super) fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(m) = self.rx.try_recv() {
            // A background save may finish while an unrelated chooser/load is active.
            // Only the completion of that blocking operation may clear its busy state.
            if !matches!(&m, Message::Saved { .. }) {
                self.busy = false;
            }
            match m {
                Message::Arranged {
                    id,
                    revision,
                    result,
                } => {
                    self.arranging = false;
                    if !self.editor.as_ref().is_some_and(|e| e.board.id == id) {
                        continue;
                    }
                    if self.editor.as_ref().is_some_and(|e| e.revision != revision)
                        || ctx.input(|i| i.pointer.any_down())
                        || self.drag.is_some()
                        || self.draft.is_some()
                        || self.filter_draft.is_some()
                        || self.busy
                        || self.quit_after_save
                    {
                        self.status =
                            "Board changed while arranging — choose Auto arrange again".into();
                        continue;
                    }
                    match result {
                        Ok(layout) => {
                            let changed = self.editor.as_ref().is_some_and(|e| {
                                layout.centers.iter().any(|(id, p)| {
                                    e.board.images.iter().any(|i| &i.id == id && i.center != *p)
                                })
                            });
                            if changed {
                                self.edit(Edit::Arrange(layout.centers));
                                if self.editor.as_ref().is_none_or(|e| e.revision == revision) {
                                    continue; // Keep the command's error and the previous camera.
                                }
                            }
                            self.view.fit_bounds(
                                layout.bounds.min,
                                layout.bounds.max,
                                Point::new(self.canvas_rect.width(), self.canvas_rect.height()),
                            );
                            self.fit_next = false;
                            self.status =
                                "Arranged visible image areas · Undo restores the layout".into();
                        }
                        Err(error) => self.fail(error),
                    }
                }
                Message::Deleted(result) => match result {
                    Ok(receipt) => {
                        let id = &receipt.entry.id;
                        if let Some(lib) = &mut self.library {
                            lib.entries.retain(|e| &e.id != id);
                        }
                        self.previews.remove(id);
                        if self.editor.as_ref().is_some_and(|e| &e.board.id == id) {
                            self.editor = None;
                            self.selected = None;
                            self.draft = None;
                            self.drag = None;
                            self.filter_draft = None;
                            self.backup_revision = None;
                            self.focus_mode = false;
                            self.textures.clear();
                        }
                        self.library_open = true;
                        self.status =
                            format!("Deleted {} — Undo delete is available", receipt.entry.name);
                        self.undo_delete = Some(receipt);
                    }
                    Err(e) => self.fail(format!("Could not delete board: {e}")),
                },
                Message::Restored(result) => match result {
                    Ok(entry) => {
                        if let Some(lib) = &mut self.library {
                            lib.entries.retain(|e| e.id != entry.id);
                            lib.entries.insert(0, entry);
                        }
                        self.undo_delete = None;
                        self.status = "Board restored to the library".into();
                    }
                    Err(e) => self.fail(format!("Could not restore board: {e}")),
                },
                Message::Library(result) => match result {
                    Ok(l) => {
                        self.status = "Local library ready".into();
                        if !l.warnings.is_empty() {
                            self.error = Some(l.warnings.join("\n"))
                        }
                        self.library = Some(l)
                    }
                    Err(e) => self.fail(format!(
                        "Cannot open local library: {e}. Portable files remain available."
                    )),
                },
                Message::Choice(kind, result) => match result {
                    Ok(paths) => match kind {
                        Kind::Images => self.add_paths(paths),
                        Kind::Import => {
                            if let Some(p) = paths.first() {
                                self.action(Action::Import(p.clone()))
                            }
                        }
                        Kind::Export => {
                            if let Some(p) = paths.first() {
                                self.export(p.clone())
                            }
                        }
                    },
                    Err(e) => self.fail(e),
                },
                Message::Added(result) => match result {
                    Ok(items) => {
                        let id = items.last().map(|i| i.id.clone());
                        self.edit(Edit::Add(items));
                        self.set_selection(id)
                    }
                    Err(e) => self.fail(e),
                },
                Message::Loaded(result, imported) => match result {
                    Ok(b) => {
                        let mut editor = Editor::new(b);
                        if imported {
                            editor.mark_changed()
                        }
                        self.editor = Some(editor);
                        self.selected = None;
                        self.drag = None;
                        self.draft = None;
                        self.filter_draft = None;
                        self.lasso = false;
                        self.fit_next = true;
                        self.library_open = false;
                        self.backup_revision = None;
                        self.status = if imported {
                            "Imported as a copy"
                        } else {
                            "Opened local board"
                        }
                        .into();
                        self.last_edit = Instant::now()
                    }
                    Err(e) => self.fail(e),
                },
                Message::Saved {
                    result,
                    id,
                    revision,
                    board,
                } => {
                    if self
                        .saving
                        .as_ref()
                        .is_some_and(|(key, rev)| key == &id && *rev == revision)
                    {
                        self.saving = None;
                    }
                    match result {
                        Ok(()) => {
                            if let Some(l) = &mut self.library {
                                l.entries.retain(|e| e.id != id);
                                l.entries.insert(
                                    0,
                                    persistence::Entry {
                                        id: id.clone(),
                                        name: board.name.clone(),
                                        count: board.images.len(),
                                        updated: board.updated,
                                        path: l.root.join(format!("{id}.moodboard")),
                                        preview: l.root.join(format!("{id}.png")),
                                    },
                                );
                            }
                            self.previews.remove(&id);
                            let current = self.editor.as_ref().is_some_and(|e| e.board.id == id);
                            let latest = self
                                .editor
                                .as_ref()
                                .is_some_and(|e| e.board.id == id && e.revision == revision);
                            if latest {
                                self.editor.as_mut().unwrap().dirty = false;
                                if !self.busy {
                                    self.status = "Saved on this device".into();
                                }
                            } else if current {
                                if !self.busy {
                                    self.status = "Newer changes waiting to save".into();
                                }
                            }
                        }
                        Err(e) => {
                            self.pending = None;
                            self.quit_after_save = false;
                            self.fail(format!(
                                "Local save failed: {e}. Use Save file to keep a portable backup."
                            ));
                            self.last_edit = Instant::now() + Duration::from_secs(30);
                        }
                    }
                }
                Message::Exported { result, revision } => match result {
                    Ok(()) => {
                        self.backup_revision = Some(revision);
                        self.status = "Portable file saved".into();
                    }
                    Err(e) => self.fail(e),
                },
            }
        }
        self.resume_pending(ctx);
    }
}
