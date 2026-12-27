use super::*;
impl Studio {
    pub(super) fn texture(
        &mut self,
        ctx: &egui::Context,
        i: &Reference,
        unclipped: bool,
    ) -> Option<egui::TextureId> {
        let limit = if self
            .editor
            .as_ref()
            .is_some_and(|e| e.board.images.len() > 24)
        {
            768
        } else {
            1280
        };
        let sig = format!(
            "{}{:?}{:?}",
            limit,
            i.filters,
            if unclipped { None } else { i.clip.as_ref() }
        );
        if self.textures.get(&i.id).is_none_or(|(s, _, _)| s != &sig) {
            match imaging::decode(&i.data) {
                Ok(base) => {
                    let base = imaging::working_copy(&base, limit);
                    let img = imaging::filtered(
                        &base,
                        i.filters,
                        if unclipped { None } else { i.clip.as_deref() },
                    );
                    let t = ctx.load_texture(
                        &i.id,
                        egui::ColorImage::from_rgba_unmultiplied(
                            [img.width() as usize, img.height() as usize],
                            &img,
                        ),
                        TextureOptions::LINEAR,
                    );
                    self.textures
                        .insert(i.id.clone(), (sig, t, imaging::AlphaMask::from_image(&img)));
                }
                Err(e) => {
                    self.fail(e);
                    return None;
                }
            }
        }
        self.textures.get(&i.id).map(|(_, t, _)| t.id())
    }
    pub(super) fn screen_pos(&self, q: Point) -> Pos2 {
        let s = self.view.screen(q);
        self.canvas_rect.min + Vec2::new(s.x, s.y)
    }
    pub(super) fn relative(&self, p: Pos2) -> Point {
        Point::new(p.x - self.canvas_rect.left(), p.y - self.canvas_rect.top())
    }
    pub(super) fn handles(&self, i: &Reference) -> [Pos2; 5] {
        let c = i.corners();
        [
            self.screen_pos(c[0]),
            self.screen_pos(c[1]),
            self.screen_pos(c[2]),
            self.screen_pos(c[3]),
            self.screen_pos(i.local_to_world(Point::new(0.5, -30. / (i.size.y * self.view.zoom)))),
        ]
    }
    pub(super) fn canvas_ui(&mut self, ui: &mut egui::Ui) {
        if self.busy || self.quit_after_save {
            ui.disable();
        }
        if !self.focus_mode {
            self.workspace_tools(ui);
        }
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        if self.focus_mode && response.double_clicked() {
            self.toggle_focus();
        }
        let old_rect = self.canvas_rect;
        self.canvas_rect = rect;
        if old_rect.is_positive() && (old_rect.size() - rect.size()).length() > 1. {
            if self.frames < 20 {
                self.fit_next = true;
            } else {
                self.view.offset.x += (rect.width() - old_rect.width()) * 0.5;
                self.view.offset.y += (rect.height() - old_rect.height()) * 0.5;
            }
        }
        if self.fit_next {
            if let Some(e) = &self.editor {
                self.view
                    .fit(&e.board, Point::new(rect.width(), rect.height()))
            }
            self.fit_next = false
        }
        let painter = ui.painter_at(rect);
        let gap = 40. * self.view.zoom;
        if gap > 16. && !self.focus_mode {
            let mut x = rect.left() + self.view.offset.x.rem_euclid(gap);
            while x < rect.right() {
                let mut y = rect.top() + self.view.offset.y.rem_euclid(gap);
                while y < rect.bottom() {
                    painter.circle_filled(Pos2::new(x, y), 0.65, Color32::from_rgb(39, 45, 41));
                    y += gap
                }
                x += gap
            }
        }
        self.canvas_input(ui, &response);
        let items = self
            .editor
            .as_ref()
            .map(|e| e.board.images.clone())
            .unwrap_or_default();
        self.textures
            .retain(|id, _| items.iter().any(|i| &i.id == id));
        if items.is_empty() {
            self.empty_canvas(ui, rect);
        }
        for mut i in items {
            if let Some(d) = &self.draft {
                if d.id == i.id {
                    i = d.clone()
                }
            }
            if Some(&i.id) == self.selected.as_ref() {
                if let Some(f) = self.filter_draft {
                    i.filters = f
                }
            }
            if let Some(texture) = self.texture(
                ui.ctx(),
                &i,
                self.lasso && Some(&i.id) == self.selected.as_ref(),
            ) {
                let mut mesh = egui::Mesh::with_texture(texture);
                let uv = [
                    Pos2::new(0., 0.),
                    Pos2::new(1., 0.),
                    Pos2::new(1., 1.),
                    Pos2::new(0., 1.),
                ];
                for (corner, uv) in i.corners().into_iter().zip(uv) {
                    mesh.vertices.push(egui::epaint::Vertex {
                        pos: self.screen_pos(corner),
                        uv,
                        color: Color32::WHITE,
                    })
                }
                mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
                painter.add(egui::Shape::mesh(mesh));
            }
        }
        if !self.focus_mode {
            if let Some(i) = self.draft.clone().or_else(|| self.selected_image()) {
                let hs = self.handles(&i);
                let stroke = Stroke::new(1.2, design::ACCENT);
                for k in 0..4 {
                    painter.line_segment([hs[k], hs[(k + 1) % 4]], stroke);
                }
                if !i.locked {
                    painter.line_segment(
                        [
                            self.screen_pos(i.local_to_world(Point::new(0.5, 0.))),
                            hs[4],
                        ],
                        stroke,
                    );
                    for h in hs {
                        painter.circle(h, 4.5, design::PANEL, stroke);
                    }
                }
                if let Some(Drag::Lasso { points }) = &self.drag {
                    let pts: Vec<_> = points
                        .iter()
                        .map(|p| self.screen_pos(i.local_to_world(*p)))
                        .collect();
                    if pts.len() > 1 {
                        painter.add(egui::Shape::line(pts, stroke));
                    }
                }
            }
        }
        if !self.focus_mode {
            self.zoom_overlay(ui, rect);
        }
        if self.lasso && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair)
        }
    }
    pub(super) fn zoom(&mut self, k: f32) {
        self.view.zoom_at(
            k,
            Point::new(
                self.canvas_rect.width() * 0.5,
                self.canvas_rect.height() * 0.5,
            ),
        )
    }
    pub(super) fn canvas_input(&mut self, ui: &egui::Ui, response: &egui::Response) {
        if self.busy || self.quit_after_save {
            return;
        }
        let ctx = ui.ctx();
        // Multi-touch intentionally suppresses hover in egui; route it by gesture origin.
        if let Some(t) = ctx
            .input(|i| i.multi_touch())
            .filter(|t| self.canvas_rect.contains(t.start_pos))
        {
            self.drag = None;
            self.draft = None;
            self.view.zoom_at(
                t.zoom_delta,
                self.relative(t.center_pos - t.translation_delta),
            );
            self.view.offset.x += t.translation_delta.x;
            self.view.offset.y += t.translation_delta.y;
            return;
        }
        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let Some(pos) = pointer else { return };
        let zoom_controls = Rect::from_center_size(
            Pos2::new(self.canvas_rect.center().x, self.canvas_rect.bottom() - 30.),
            Vec2::new(240., 42.),
        );
        if !self.focus_mode && zoom_controls.contains(pos) && self.drag.is_none() {
            return;
        }

        let rp = self.relative(pos);
        let world = self.view.world(rp);
        if response.hovered() {
            let native_zoom = ctx.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| {
                        if let egui::Event::Zoom(z) = e {
                            Some(*z)
                        } else {
                            None
                        }
                    })
                    .product::<f32>()
            });
            if native_zoom != 1.0 {
                self.view.zoom_at(native_zoom, rp);
            }
            let (scroll, ctrl, shift) = ctx.input(|i| {
                (
                    i.raw_scroll_delta,
                    i.modifiers.ctrl || i.modifiers.command,
                    i.modifiers.shift,
                )
            });
            if scroll != Vec2::ZERO {
                let precise = ctx.input(|i| {
                    i.events.iter().any(|e| {
                        matches!(
                            e,
                            egui::Event::MouseWheel {
                                unit: egui::MouseWheelUnit::Point,
                                ..
                            }
                        )
                    })
                });
                if precise && !ctrl && !shift {
                    self.view.offset.x += scroll.x;
                    self.view.offset.y += scroll.y;
                } else if shift {
                    self.view.offset.x += scroll.x + scroll.y;
                    self.view.offset.y += if scroll.x != 0. { scroll.y } else { 0. }
                } else {
                    self.view
                        .zoom_at((scroll.y * if ctrl { 0.012 } else { 0.002 }).exp(), rp)
                }
            }
        }
        let primary_pressed = ctx.input(|i| i.pointer.button_pressed(PointerButton::Primary));
        let middle_pressed = ctx.input(|i| i.pointer.button_pressed(PointerButton::Middle));
        let space = ctx.input(|i| i.key_down(Key::Space));
        if response.hovered() && (primary_pressed || middle_pressed) {
            if space || middle_pressed || self.focus_mode {
                self.drag = Some(Drag::Pan {
                    start: rp,
                    offset: self.view.offset,
                });
                return;
            }
            if self.lasso {
                if let Some(i) = self.selected_image() {
                    self.drag = Some(Drag::Lasso {
                        points: vec![{
                            let q = i.world_to_local(world);
                            Point::new(q.x.clamp(0., 1.), q.y.clamp(0., 1.))
                        }],
                    });
                    return;
                }
            }
            if let Some(i) = self.selected_image().filter(|i| !i.locked) {
                if let Some(k) = self.handles(&i).iter().position(|p| p.distance(pos) < 13.) {
                    self.drag = Some(if k == 4 {
                        Drag::Rotate {
                            start_angle: (world.y - i.center.y).atan2(world.x - i.center.x),
                            original: i,
                        }
                    } else {
                        Drag::Resize {
                            start: world,
                            original: i,
                        }
                    });
                    return;
                }
            }
            let hit =
                self.editor
                    .as_ref()
                    .and_then(|e| {
                        e.board.images.iter().rev().find(|i| {
                            i.contains(world)
                                && self.textures.get(&i.id).is_none_or(|(_, _, mask)| {
                                    mask.contains(i.world_to_local(world))
                                })
                        })
                    })
                    .cloned();
            self.set_selection(hit.as_ref().map(|i| i.id.clone()));
            self.drag = Some(if let Some(original) = hit.filter(|i| !i.locked) {
                Drag::Move {
                    start: world,
                    original,
                }
            } else {
                Drag::Pan {
                    start: rp,
                    offset: self.view.offset,
                }
            });
        }
        if let Some(d) = self.drag.as_mut() {
            match d {
                Drag::Pan { start, offset } => {
                    self.view.offset =
                        Point::new(offset.x + rp.x - start.x, offset.y + rp.y - start.y)
                }
                Drag::Move { start, original } => {
                    let mut i = original.clone();
                    i.center = Point::new(
                        original.center.x + world.x - start.x,
                        original.center.y + world.y - start.y,
                    );
                    self.draft = Some(i)
                }
                Drag::Resize { start, original } => {
                    let mut i = original.clone();
                    i.size = crate::viewport::resized(original, *start, world);
                    self.draft = Some(i)
                }
                Drag::Rotate {
                    start_angle,
                    original,
                } => {
                    let mut i = original.clone();
                    i.angle = original.angle + (world.y - i.center.y).atan2(world.x - i.center.x)
                        - *start_angle;
                    self.draft = Some(i)
                }
                Drag::Lasso { points } => {
                    if let Some(i) = self.editor.as_ref().and_then(|e| {
                        e.board
                            .images
                            .iter()
                            .find(|i| Some(&i.id) == self.selected.as_ref())
                    }) {
                        let mut q = i.world_to_local(world);
                        q.x = q.x.clamp(0., 1.);
                        q.y = q.y.clamp(0., 1.);
                        if points.len() < 5000
                            && points.last().is_none_or(|p| {
                                Point::new((p.x - q.x) * i.size.x, (p.y - q.y) * i.size.y)
                                    .distance(Point::default())
                                    * self.view.zoom
                                    > 2.
                            })
                        {
                            points.push(q)
                        }
                    }
                }
            }
        }
        if ctx.input(|i| i.pointer.any_released()) {
            if let Some(Drag::Lasso { points }) = self.drag.take() {
                if polygon_area(&points) > 0.0001 {
                    if let Some(id) = self.selected.clone() {
                        self.edit(Edit::Clip {
                            id,
                            points: Some(points),
                        })
                    }
                } else {
                    self.fail("Draw a larger closed shape to keep.".into())
                }
                self.lasso = false
            }
            if let Some(i) = self.draft.take() {
                self.edit(Edit::Transform {
                    id: i.id,
                    center: i.center,
                    size: i.size,
                    angle: i.angle,
                })
            }
            self.drag = None;
        }
    }
    pub(super) fn keyboard(&mut self, ctx: &egui::Context) {
        if self.busy || self.quit_after_save {
            return;
        }
        if ctx.wants_keyboard_input()
            || self.delete_target.is_some()
            || self.name_dialog.is_some()
            || self.help
            || self.library_open
        {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for e in events {
            if !self.focus_mode
                && matches!(&e,egui::Event::Key{key:Key::V,pressed:false,modifiers,..} if modifiers.command)
            {
                self.paste();
                continue;
            }
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = e
            {
                if key == Key::F {
                    self.toggle_focus();
                    continue;
                }
                if self.focus_mode {
                    match key {
                        Key::Escape => self.toggle_focus(),
                        Key::Plus | Key::Equals => self.zoom(1.2),
                        Key::Minus => self.zoom(1. / 1.2),
                        Key::Num0 => self.fit_next = true,
                        Key::ArrowLeft => self.view.offset.x += 30.,
                        Key::ArrowRight => self.view.offset.x -= 30.,
                        Key::ArrowUp => self.view.offset.y += 30.,
                        Key::ArrowDown => self.view.offset.y -= 30.,
                        _ => {}
                    }
                    continue;
                }
                if key == Key::Escape {
                    self.drag = None;
                    self.draft = None;
                    self.filter_draft = None;
                    self.lasso = false;
                    self.selected = None
                }
                if key == Key::Z && modifiers.command {
                    self.commit_filters();
                    if let Some(e) = &mut self.editor {
                        if modifiers.shift {
                            e.redo()
                        } else {
                            e.undo()
                        }
                        self.last_edit = Instant::now();
                    }
                }
                if key == Key::Delete || key == Key::Backspace {
                    if let Some(id) = self.selected.take() {
                        self.edit(Edit::Remove(id))
                    }
                }
                if key == Key::Plus || key == Key::Equals {
                    self.zoom(1.2)
                }
                if key == Key::Minus {
                    self.zoom(1. / 1.2)
                }
                if key == Key::Num0 {
                    self.fit_next = true
                }
                let (dx, dy) = match key {
                    Key::ArrowLeft => (-1., 0.),
                    Key::ArrowRight => (1., 0.),
                    Key::ArrowUp => (0., -1.),
                    Key::ArrowDown => (0., 1.),
                    _ => (0., 0.),
                };
                if dx != 0. || dy != 0. {
                    if let Some(i) = self.selected_image().filter(|i| !i.locked) {
                        let s = if modifiers.shift { 10. } else { 1. };
                        self.edit(Edit::Move {
                            id: i.id,
                            to: Point::new(i.center.x + dx * s, i.center.y + dy * s),
                        })
                    } else {
                        self.view.offset.x -= dx * 30.;
                        self.view.offset.y -= dy * 30.
                    }
                }
                if key == Key::S && modifiers.command && !self.busy {
                    self.commit_filters();
                    self.choose(Kind::Export)
                }
            }
        }
    }
}
