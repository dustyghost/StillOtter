use super::*;
use std::{io::Cursor, sync::Arc};
fn scene() -> (egui::Context, Studio) {
    let ctx = egui::Context::default();
    let mut s = Studio::with_context(&ctx, false);
    for _ in 0..200 {
        if !s.busy && s.saving.is_none() {
            break;
        }
        s.poll(&ctx);
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut img = image::RgbaImage::from_pixel(100, 80, image::Rgba([210, 100, 45, 255]));
    for y in 20..60 {
        for x in 25..75 {
            img.put_pixel(x, y, image::Rgba([40, 120, 190, 255]));
        }
    }
    let mut bytes = Cursor::new(vec![]);
    img.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    let mut b = Board::new("Synthetic scene");
    let reference = Reference {
        id: id(),
        name: "test.png".into(),
        data: Arc::new(bytes.into_inner()),
        center: Point::new(0., 0.),
        size: Point::new(320., 256.),
        angle: 0.,
        locked: false,
        clip: None,
        filters: Filters::default(),
    };
    s.selected = Some(reference.id.clone());
    b.images.push(reference);
    s.editor = Some(Editor::new(b));
    s.library_open = false;
    s.busy = false;
    s.last_edit = Instant::now() + Duration::from_secs(3600);
    (ctx, s)
}
fn frame(ctx: &egui::Context, s: &mut Studio, events: Vec<egui::Event>) -> egui::FullOutput {
    let output = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 850.))),
            events,
            ..Default::default()
        },
        |ctx| s.ui(ctx),
    );
    assert!(!output.shapes.is_empty());
    output
}
fn down(pos: Pos2, button: PointerButton) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button,
            pressed: true,
            modifiers: Default::default(),
        },
    ]
}
fn up(pos: Pos2, button: PointerButton) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button,
            pressed: false,
            modifiers: Default::default(),
        },
    ]
}
fn drag(ctx: &egui::Context, s: &mut Studio, from: Pos2, to: Pos2) {
    frame(ctx, s, down(from, PointerButton::Primary));
    frame(ctx, s, vec![egui::Event::PointerMoved(to)]);
    frame(ctx, s, up(to, PointerButton::Primary));
}
#[test]
fn native_canvas_move_resize_rotate_lasso_and_undo() {
    let (ctx, mut s) = scene();
    frame(&ctx, &mut s, vec![]);
    let from = s.screen_pos(s.selected_image().unwrap().center);
    drag(&ctx, &mut s, from, from + Vec2::new(70., 40.));
    assert!(
        (s.selected_image().unwrap().center.x - 70. / s.view.zoom).abs() < 0.01,
        "center={:?} zoom={}",
        s.selected_image().unwrap().center,
        s.view.zoom
    );
    let i = s.selected_image().unwrap();
    let corner = s.handles(&i)[2];
    drag(&ctx, &mut s, corner, corner + Vec2::new(55., 60.));
    assert!(s.selected_image().unwrap().size.x > i.size.x);
    let i = s.selected_image().unwrap();
    let handle = s.handles(&i)[4];
    let center = s.screen_pos(i.center);
    let delta = handle - center;
    let rotated = center + Vec2::new(delta.x * 0.7 - delta.y * 0.7, delta.x * 0.7 + delta.y * 0.7);
    drag(&ctx, &mut s, handle, rotated);
    assert!(s.selected_image().unwrap().angle.abs() > 0.4);
    let i = s.selected_image().unwrap();
    s.lasso = true;
    let local = [
        Point::new(0.15, 0.15),
        Point::new(0.85, 0.15),
        Point::new(0.85, 0.85),
        Point::new(0.15, 0.85),
    ];
    let points = local.map(|q| s.screen_pos(i.local_to_world(q)));
    frame(&ctx, &mut s, down(points[0], PointerButton::Primary));
    for p in points.iter().skip(1) {
        frame(&ctx, &mut s, vec![egui::Event::PointerMoved(*p)]);
    }
    frame(&ctx, &mut s, up(points[0], PointerButton::Primary));
    let cut = s.selected_image().unwrap();
    assert!(cut.clip.is_some());
    assert!(cut.clip.as_ref().unwrap()[0].distance(local[0]) < 0.001);
    s.editor.as_mut().unwrap().undo();
    assert!(s.selected_image().unwrap().clip.is_none());
    s.editor.as_mut().unwrap().redo();
    assert!(s.selected_image().unwrap().clip.is_some());
}
#[test]
fn native_pinch_precise_pan_keyboard_and_focus() {
    let (ctx, mut s) = scene();
    frame(&ctx, &mut s, vec![]);
    for _ in 0..3 {
        frame(&ctx, &mut s, vec![]);
    }
    let at = s.canvas_rect.center();
    let anchor = s.view.world(s.relative(at));
    let z = s.view.zoom;
    frame(
        &ctx,
        &mut s,
        vec![egui::Event::PointerMoved(at), egui::Event::Zoom(1.3)],
    );
    assert!(s.view.zoom > z);
    assert!(s.view.world(s.relative(at)).distance(anchor) < 0.001);
    let old = s.view.offset;
    frame(
        &ctx,
        &mut s,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: Vec2::new(30., 20.),
            modifiers: Default::default(),
        }],
    );
    assert!(s.view.offset.distance(old) > 20.);
    let key = |key, modifiers| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    let old = s.selected_image().unwrap().center;
    frame(
        &ctx,
        &mut s,
        vec![key(
            Key::ArrowRight,
            egui::Modifiers {
                shift: true,
                ..Default::default()
            },
        )],
    );
    assert_eq!(s.selected_image().unwrap().center.x, old.x + 10.);
    frame(
        &ctx,
        &mut s,
        vec![key(
            Key::Z,
            egui::Modifiers {
                ctrl: true,
                command: true,
                ..Default::default()
            },
        )],
    );
    assert_eq!(s.selected_image().unwrap().center, old);
    s.name_dialog = Some(true);
    let old = s.selected_image().unwrap().center;
    frame(&ctx, &mut s, vec![key(Key::ArrowRight, Default::default())]);
    assert_eq!(s.selected_image().unwrap().center, old);
}
#[test]
fn synthetic_two_finger_touch_pan_and_zoom() {
    let (ctx, mut s) = scene();
    frame(&ctx, &mut s, vec![]);
    let center = s.canvas_rect.center();
    let touch = |n, phase, pos| egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(n),
        phase,
        pos,
        force: None,
    };
    frame(
        &ctx,
        &mut s,
        vec![
            egui::Event::PointerMoved(center),
            touch(1, egui::TouchPhase::Start, center - Vec2::new(50., 0.)),
            touch(2, egui::TouchPhase::Start, center + Vec2::new(50., 0.)),
        ],
    );
    frame(&ctx, &mut s, vec![]);
    let old = s.view;
    let anchor = old.world(s.relative(center));
    frame(
        &ctx,
        &mut s,
        vec![
            touch(
                1,
                egui::TouchPhase::Move,
                center - Vec2::new(60., 0.) + Vec2::new(25., 10.),
            ),
            touch(
                2,
                egui::TouchPhase::Move,
                center + Vec2::new(60., 0.) + Vec2::new(25., 10.),
            ),
        ],
    );
    assert!(
        s.view.zoom > old.zoom,
        "old={:?} new={:?} touch={:?} pointer={:?} rect={:?}",
        old,
        s.view,
        ctx.input(|i| i.multi_touch()),
        ctx.input(|i| i.pointer.interact_pos()),
        s.canvas_rect
    );
    assert_ne!(s.view.offset, old.offset);
    assert!(
        s.view
            .world(s.relative(center + Vec2::new(25., 10.)))
            .distance(anchor)
            < 0.001
    );
    frame(
        &ctx,
        &mut s,
        vec![
            touch(1, egui::TouchPhase::End, center),
            touch(2, egui::TouchPhase::End, center),
        ],
    );
}
#[test]
fn native_drop_reads_multiple_files_off_ui_thread() {
    let (ctx, mut s) = scene();
    frame(&ctx, &mut s, vec![]);
    let dir = std::env::temp_dir().join(format!("stillotter-drop-{}", id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("synthetic.png");
    std::fs::write(&path, &*s.selected_image().unwrap().data).unwrap();
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 850.))),
            dropped_files: vec![
                egui::DroppedFile {
                    path: Some(path.clone()),
                    ..Default::default()
                },
                egui::DroppedFile {
                    path: Some(path),
                    ..Default::default()
                },
            ],
            ..Default::default()
        },
        |ctx| s.ui(ctx),
    );
    for _ in 0..200 {
        frame(&ctx, &mut s, vec![]);
        if !s.busy && s.saving.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(s.editor.as_ref().unwrap().board.images.len(), 3);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn failed_autosave_keeps_board_until_a_portable_backup_exists() {
    let (ctx, mut s) = scene();
    let dir = std::env::temp_dir().join(format!("stillotter-failed-save-{}", id()));
    std::fs::create_dir_all(&dir).unwrap();
    let badroot = dir.join("a-file");
    std::fs::write(&badroot, b"preserve this").unwrap();
    s.library = Some(Library {
        root: badroot,
        entries: vec![],
        warnings: vec![],
    });
    s.editor.as_mut().unwrap().mark_changed();
    let original = s.editor.as_ref().unwrap().board.id.clone();
    s.action(Action::New("Next board".into()));
    for _ in 0..200 {
        s.poll(&ctx);
        if !s.busy && s.saving.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(s.editor.as_ref().unwrap().board.id, original);
    assert!(s.editor.as_ref().unwrap().dirty);
    assert!(s.pending.is_none());
    assert!(s.error.as_ref().unwrap().contains("Local save failed"));
    let backup = dir.join("backup.moodboard");
    s.export(backup.clone());
    for _ in 0..200 {
        s.poll(&ctx);
        if !s.busy && s.saving.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(backup.exists());
    assert_eq!(s.backup_revision, Some(s.editor.as_ref().unwrap().revision));
    s.action(Action::New("Next board".into()));
    assert_ne!(s.editor.as_ref().unwrap().board.id, original);
    assert_eq!(persistence::read_board(&backup).unwrap().id, original);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn dropping_into_empty_library_creates_a_board_at_finite_coordinates() {
    let (ctx, mut s) = scene();
    let data = s.selected_image().unwrap().data;
    s.editor = None;
    s.selected = None;
    s.canvas_rect = Rect::NOTHING;
    s.library_open = true;
    let dir = std::env::temp_dir().join(format!("stillotter-empty-drop-{}", id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("reference.png");
    std::fs::write(&path, &*data).unwrap();
    s.add_paths(vec![path]);
    for _ in 0..200 {
        s.poll(&ctx);
        if !s.busy && s.saving.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let b = &s.editor.as_ref().unwrap().board;
    assert_eq!(b.images.len(), 1);
    assert!(b.images[0].center.finite());
    assert_eq!(b.images[0].center, Point::default());
    assert!(!s.library_open);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn focus_mode_hides_chrome_keeps_images_and_pans_without_editing() {
    let (ctx, mut s) = scene();
    for _ in 0..3 {
        frame(&ctx, &mut s, vec![]);
    }
    let key = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    let before = s.selected_image().unwrap().center;
    frame(&ctx, &mut s, vec![key(Key::F)]);
    assert!(s.focus_mode);
    for _ in 0..3 {
        frame(&ctx, &mut s, vec![]);
    }
    assert!((s.canvas_rect.width() - 1280.).abs() < 1.);
    assert!(s.canvas_rect.top() < 1.);
    let old = s.view.offset;
    let at = s.canvas_rect.center();
    drag(&ctx, &mut s, at, at + Vec2::new(60., 30.));
    assert_eq!(s.selected_image().unwrap().center, before);
    assert!(s.view.offset.distance(old) > 30.);
    frame(&ctx, &mut s, vec![key(Key::Delete)]);
    assert_eq!(s.editor.as_ref().unwrap().board.images.len(), 1);
    frame(&ctx, &mut s, vec![key(Key::Escape)]);
    assert!(!s.focus_mode);
}

#[test]
fn zoom_overlay_click_changes_camera_without_moving_reference() {
    let (ctx, mut studio) = scene();
    for _ in 0..3 {
        frame(&ctx, &mut studio, vec![]);
    }
    let image_center = studio.selected_image().unwrap().center;
    let before = studio.view.zoom;
    let output = frame(&ctx, &mut studio, vec![]);
    fn find_minus(shape: &egui::Shape) -> Option<Pos2> {
        match shape {
            egui::Shape::Text(t) if t.galley.job.text == "−" => {
                Some(t.pos + t.galley.rect.center().to_vec2())
            }
            egui::Shape::Vec(shapes) => shapes.iter().find_map(find_minus),
            _ => None,
        }
    }
    let at = output
        .shapes
        .iter()
        .find_map(|s| find_minus(&s.shape))
        .expect("zoom-out control should be painted");
    frame(&ctx, &mut studio, vec![egui::Event::PointerMoved(at)]);
    frame(&ctx, &mut studio, down(at, PointerButton::Primary));
    frame(&ctx, &mut studio, up(at, PointerButton::Primary));
    assert_eq!(studio.selected_image().unwrap().center, image_center);
    assert!(
        studio.view.zoom < before,
        "zoom overlay should zoom out: {} -> {}",
        before,
        studio.view.zoom
    );
}

fn wait_for_jobs(ctx: &egui::Context, s: &mut Studio) {
    for _ in 0..500 {
        s.poll(ctx);
        if !s.busy && s.saving.is_none() {
            return;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("background job did not finish");
}
fn inject_saved(s: &mut Studio, board: Board, revision: u64) {
    s.tx.send(Message::Saved {
        result: Ok(()),
        id: board.id.clone(),
        revision,
        board,
    })
    .unwrap();
}
#[test]
fn autosave_waits_thirty_seconds_and_keeps_the_interface_enabled() {
    let (ctx, mut s) = scene();
    s.editor.as_mut().unwrap().mark_changed();
    s.last_edit = Instant::now() - Duration::from_secs(3);
    frame(&ctx, &mut s, vec![]);
    assert!(s.saving.is_none());
    assert!(!s.busy);
    s.last_edit = Instant::now() - Duration::from_secs(31);
    frame(&ctx, &mut s, vec![]);
    assert!(s.saving.is_some());
    assert!(
        !s.busy,
        "autosave must not set the interface-wide busy flag"
    );
    wait_for_jobs(&ctx, &mut s);
    assert!(!s.editor.as_ref().unwrap().dirty);
}
#[test]
fn editing_during_a_save_remains_possible_and_stale_completion_keeps_changes_dirty() {
    let (ctx, mut s) = scene();
    for _ in 0..3 {
        frame(&ctx, &mut s, vec![]);
    }
    s.editor.as_mut().unwrap().mark_changed();
    let snapshot = s.editor.as_ref().unwrap().board.clone();
    let revision = s.editor.as_ref().unwrap().revision;
    s.saving = Some((snapshot.id.clone(), revision));
    let original = s.selected_image().unwrap().center;
    frame(
        &ctx,
        &mut s,
        vec![egui::Event::Key {
            key: Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(s.selected_image().unwrap().center.x, original.x + 1.);
    assert!(!s.busy);
    inject_saved(&mut s, snapshot, revision);
    s.poll(&ctx);
    assert!(s.editor.as_ref().unwrap().dirty);
    assert!(s.saving.is_none());
    assert_eq!(s.selected_image().unwrap().center.x, original.x + 1.);
}
#[test]
fn a_save_completion_cannot_unlock_an_unrelated_file_operation() {
    let (ctx, mut s) = scene();
    s.editor.as_mut().unwrap().mark_changed();
    let snapshot = s.editor.as_ref().unwrap().board.clone();
    let revision = s.editor.as_ref().unwrap().revision;
    s.saving = Some((snapshot.id.clone(), revision));
    s.busy = true;
    inject_saved(&mut s, snapshot, revision);
    s.poll(&ctx);
    assert!(s.busy);
    assert!(s.saving.is_none());
}
#[test]
fn queued_switch_saves_the_latest_edits_before_opening_another_board() {
    let (ctx, mut s) = scene();
    s.editor.as_mut().unwrap().mark_changed();
    let snapshot = s.editor.as_ref().unwrap().board.clone();
    let original_id = snapshot.id.clone();
    let revision = s.editor.as_ref().unwrap().revision;
    s.saving = Some((original_id.clone(), revision));
    s.action(Action::New("Next board".into()));
    let i = s.selected_image().unwrap();
    s.edit(Edit::Move {
        id: i.id,
        to: Point::new(333., 444.),
    });
    inject_saved(&mut s, snapshot, revision);
    s.poll(&ctx);
    assert_eq!(s.editor.as_ref().unwrap().board.id, original_id);
    assert!(s.saving.is_some());
    wait_for_jobs(&ctx, &mut s);
    assert_eq!(s.editor.as_ref().unwrap().board.name, "Next board");
    let stored = persistence::read_board(
        &s.library
            .as_ref()
            .unwrap()
            .root
            .join(format!("{original_id}.moodboard")),
    )
    .unwrap();
    assert_eq!(stored.images[0].center, Point::new(333., 444.));
}
#[test]
fn deleting_a_board_waits_for_its_save_and_undo_restores_latest_data() {
    let (ctx, mut s) = scene();
    s.editor.as_mut().unwrap().mark_changed();
    s.save();
    wait_for_jobs(&ctx, &mut s);
    let entry = s.library.as_ref().unwrap().entries[0].clone();
    let snapshot = s.editor.as_ref().unwrap().board.clone();
    let revision = s.editor.as_ref().unwrap().revision;
    s.saving = Some((entry.id.clone(), revision));
    let i = s.selected_image().unwrap();
    s.edit(Edit::Move {
        id: i.id,
        to: Point::new(155., 266.),
    });
    s.action(Action::Delete(entry.clone()));
    assert!(s.pending.is_some());
    assert!(entry.path.exists());
    inject_saved(&mut s, snapshot, revision);
    wait_for_jobs(&ctx, &mut s);
    assert!(s.editor.is_none());
    assert!(!entry.path.exists());
    assert!(s.library.as_ref().unwrap().entries.is_empty());
    assert!(s.undo_delete.as_ref().unwrap().trashed.exists());
    s.restore_delete();
    wait_for_jobs(&ctx, &mut s);
    let b = persistence::read_board(&entry.path).unwrap();
    assert_eq!(b.images[0].center, Point::new(155., 266.));
    assert_eq!(s.library.as_ref().unwrap().entries.len(), 1);
    assert!(s.undo_delete.is_none());
}

#[test]
fn board_card_delete_requires_confirmation_and_can_be_undone_from_library() {
    fn label_point(output: &egui::FullOutput, label: &str) -> Pos2 {
        fn find(shape: &egui::Shape, label: &str) -> Option<Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => {
                    Some(t.pos + t.galley.rect.center().to_vec2())
                }
                egui::Shape::Vec(shapes) => shapes.iter().rev().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        output
            .shapes
            .iter()
            .rev()
            .find_map(|s| find(&s.shape, label))
            .unwrap_or_else(|| panic!("missing painted control: {label}"))
    }
    fn click(ctx: &egui::Context, s: &mut Studio, at: Pos2) {
        frame(ctx, s, vec![egui::Event::PointerMoved(at)]);
        frame(ctx, s, down(at, PointerButton::Primary));
        frame(ctx, s, up(at, PointerButton::Primary));
    }
    let (ctx, mut s) = scene();
    s.editor.as_mut().unwrap().mark_changed();
    s.save();
    wait_for_jobs(&ctx, &mut s);
    let path = s.library.as_ref().unwrap().entries[0].path.clone();
    s.library_open = true;
    for _ in 0..3 {
        frame(&ctx, &mut s, vec![]);
    }
    let out = frame(&ctx, &mut s, vec![]);
    let at = label_point(&out, "Delete board");
    click(&ctx, &mut s, at);
    assert!(s.delete_target.is_some());
    assert!(path.exists());
    assert!(s.library_open, "delete must not also open the board card");
    frame(
        &ctx,
        &mut s,
        vec![egui::Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(s.delete_target.is_none());
    assert!(path.exists());
    let out = frame(&ctx, &mut s, vec![]);
    click(&ctx, &mut s, label_point(&out, "Delete board"));
    let out = frame(&ctx, &mut s, vec![]);
    click(&ctx, &mut s, label_point(&out, "Delete board"));
    wait_for_jobs(&ctx, &mut s);
    assert!(!path.exists());
    assert!(s.editor.is_none());
    let out = frame(&ctx, &mut s, vec![]);
    click(&ctx, &mut s, label_point(&out, "Undo delete"));
    wait_for_jobs(&ctx, &mut s);
    assert!(path.exists());
    assert_eq!(s.library.as_ref().unwrap().entries.len(), 1);
}

#[test]
fn closing_waits_for_save_without_accepting_last_frame_edits() {
    let (ctx, mut s) = scene();
    for _ in 0..3 {
        frame(&ctx, &mut s, vec![]);
    }
    let before = s.selected_image().unwrap().center;
    s.editor.as_mut().unwrap().mark_changed();
    let snapshot = s.editor.as_ref().unwrap().board.clone();
    s.saving = Some((snapshot.id, s.editor.as_ref().unwrap().revision));
    s.quit_after_save = true;
    frame(
        &ctx,
        &mut s,
        vec![egui::Event::Key {
            key: Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(s.selected_image().unwrap().center, before);
    assert!(s.saving.is_some());
}

fn individual_reset_points(output: &egui::FullOutput) -> Vec<Pos2> {
    fn find(shape: &egui::Shape, points: &mut Vec<Pos2>) {
        match shape {
            egui::Shape::Text(t) if t.galley.job.text == "Reset" => {
                points.push(t.pos + t.galley.rect.center().to_vec2());
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| find(s, points)),
            _ => {}
        }
    }
    let mut points = vec![];
    for shape in &output.shapes {
        find(&shape.shape, &mut points);
    }
    points.sort_by(|a, b| a.y.total_cmp(&b.y));
    assert_eq!(
        points.len(),
        6,
        "Rotation and all five filters need visible resets"
    );
    points
}
fn click_control(ctx: &egui::Context, s: &mut Studio, at: Pos2) {
    frame(ctx, s, vec![egui::Event::PointerMoved(at)]);
    frame(ctx, s, down(at, PointerButton::Primary));
    frame(ctx, s, up(at, PointerButton::Primary));
}
#[test]
fn individual_resets_preserve_other_controls_and_are_undoable() {
    for control in 0..6 {
        let (ctx, mut s) = scene();
        let image = &mut s.editor.as_mut().unwrap().board.images[0];
        image.angle = 0.7;
        image.filters = Filters {
            grayscale: 0.6,
            hue: 50.,
            saturation: 0.8,
            contrast: 1.3,
            brightness: 1.4,
        };
        let original = image.clone();
        for _ in 0..3 {
            frame(&ctx, &mut s, vec![]);
        }
        let out = frame(&ctx, &mut s, vec![]);
        let point = individual_reset_points(&out)[control];
        click_control(&ctx, &mut s, point);
        let mut expected = original.clone();
        match control {
            0 => expected.angle = 0.,
            1 => expected.filters.grayscale = 0.,
            2 => expected.filters.hue = 0.,
            3 => expected.filters.saturation = 1.,
            4 => expected.filters.contrast = 1.,
            5 => expected.filters.brightness = 1.,
            _ => unreachable!(),
        }
        let actual = s.selected_image().unwrap();
        assert_eq!(actual.angle, expected.angle);
        assert_eq!(actual.filters, expected.filters);
        assert_eq!(actual.center, original.center);
        assert_eq!(actual.size, original.size);
        assert_eq!(actual.data, original.data);
        let revision = s.editor.as_ref().unwrap().revision;
        // Clicking the now-disabled reset must not create another undo step.
        click_control(&ctx, &mut s, point);
        assert_eq!(s.editor.as_ref().unwrap().revision, revision);
        s.editor.as_mut().unwrap().undo();
        assert_eq!(s.selected_image().unwrap().filters, original.filters);
        assert_eq!(s.selected_image().unwrap().angle, original.angle);
        s.editor.as_mut().unwrap().redo();
        assert_eq!(s.selected_image().unwrap().filters, expected.filters);
        assert_eq!(s.selected_image().unwrap().angle, expected.angle);
    }
}
#[test]
fn resetting_one_filter_keeps_other_pending_filter_adjustments() {
    let (ctx, mut s) = scene();
    for _ in 0..3 {
        frame(&ctx, &mut s, vec![]);
    }
    s.filter_draft = Some(Filters {
        hue: 55.,
        contrast: 1.6,
        brightness: 0.7,
        ..Default::default()
    });
    let out = frame(&ctx, &mut s, vec![]);
    click_control(&ctx, &mut s, individual_reset_points(&out)[2]);
    let filters = s.selected_image().unwrap().filters;
    assert_eq!(filters.hue, 0.);
    assert_eq!(filters.contrast, 1.6);
    assert_eq!(filters.brightness, 0.7);
    assert!(s.filter_draft.is_none());
    assert!(s.editor.as_ref().unwrap().dirty);
}

#[test]
fn background_auto_arrange_can_be_undone_without_disabling_editing() {
    let (ctx, mut s) = scene();
    let mut second = s.editor.as_ref().unwrap().board.images[0].clone();
    second.id = id();
    s.editor.as_mut().unwrap().board.images.push(second);
    for _ in 0..3 {
        frame(&ctx, &mut s, vec![]);
    }
    let before = s.editor.as_ref().unwrap().board.clone();
    s.auto_arrange();
    assert!(s.arranging);
    assert!(!s.busy);
    for _ in 0..500 {
        s.poll(&ctx);
        if !s.arranging {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(!s.arranging);
    assert_ne!(
        s.editor.as_ref().unwrap().board.images[0].center,
        s.editor.as_ref().unwrap().board.images[1].center
    );
    assert!(s.editor.as_ref().unwrap().dirty);
    s.editor.as_mut().unwrap().undo();
    for (a, b) in s
        .editor
        .as_ref()
        .unwrap()
        .board
        .images
        .iter()
        .zip(before.images)
    {
        assert_eq!(a.center, b.center);
    }
}
#[test]
fn stale_auto_arrangement_cannot_replace_concurrent_edits() {
    let (ctx, mut s) = scene();
    let old = s.editor.as_ref().unwrap();
    let id = old.board.id.clone();
    let revision = old.revision;
    let image = old.board.images[0].id.clone();
    s.arranging = true;
    let result = crate::arrangement::pack(
        &[(
            image.clone(),
            crate::arrangement::Bounds {
                min: Point::new(-50., -50.),
                max: Point::new(50., 50.),
            },
        )],
        1.,
        20.,
    );
    s.edit(Edit::Move {
        id: image,
        to: Point::new(700., 900.),
    });
    s.tx.send(Message::Arranged {
        id,
        revision,
        result,
    })
    .unwrap();
    s.poll(&ctx);
    assert!(!s.arranging);
    assert_eq!(s.selected_image().unwrap().center, Point::new(700., 900.));
}

#[test]
fn transparent_margins_do_not_intercept_clicks_on_visible_neighbours() {
    let (ctx, mut s) = scene();
    let lower = s.selected.clone().unwrap();
    let mut top = s.selected_image().unwrap();
    top.id = id();
    let mut pixels = image::RgbaImage::from_pixel(100, 80, image::Rgba([0, 0, 0, 0]));
    for y in 0..80 {
        for x in 70..100 {
            pixels.put_pixel(x, y, image::Rgba([220, 100, 50, 255]));
        }
    }
    let mut bytes = Cursor::new(vec![]);
    pixels
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    top.data = Arc::new(bytes.into_inner());
    s.editor.as_mut().unwrap().board.images.push(top.clone());
    s.selected = Some(top.id.clone());
    for _ in 0..3 {
        frame(&ctx, &mut s, vec![]);
    }
    let at = s.screen_pos(top.local_to_world(Point::new(0.2, 0.5)));
    click_control(&ctx, &mut s, at);
    assert_eq!(s.selected.as_ref(), Some(&lower));
    let at = s.screen_pos(top.local_to_world(Point::new(0.9, 0.5)));
    click_control(&ctx, &mut s, at);
    assert_eq!(s.selected.as_ref(), Some(&top.id));
}

#[test]
fn locked_image_drag_and_arrows_pan_and_zoom_still_works() {
    let (ctx, mut s) = scene();
    for _ in 0..3 {
        frame(&ctx, &mut s, vec![]);
    }
    let output = frame(&ctx, &mut s, vec![]);
    let at = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(t) if t.galley.job.text == "Lock position" => {
                Some(t.pos + t.galley.rect.center().to_vec2())
            }
            _ => None,
        })
        .unwrap();
    click_control(&ctx, &mut s, at);
    let image = s.selected_image().unwrap();
    assert!(image.locked);
    let from = s.screen_pos(image.center);
    let offset = s.view.offset;
    drag(&ctx, &mut s, from, from + Vec2::new(40., 20.));
    assert!(s.view.offset.distance(offset) > 35.);
    let offset = s.view.offset;
    frame(
        &ctx,
        &mut s,
        vec![egui::Event::Key {
            key: Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert_ne!(s.view.offset, offset);
    let zoom = s.view.zoom;
    frame(
        &ctx,
        &mut s,
        vec![egui::Event::PointerMoved(from), egui::Event::Zoom(1.2)],
    );
    assert!(s.view.zoom > zoom);
    let after = s.selected_image().unwrap();
    assert_eq!(
        (after.center, after.size, after.angle),
        (image.center, image.size, image.angle)
    );
    click_control(&ctx, &mut s, at);
    assert!(!s.selected_image().unwrap().locked);
}

#[test]
fn auto_arrange_leaves_locked_image_fixed() {
    let (ctx, mut s) = scene();
    let images = &mut s.editor.as_mut().unwrap().board.images;
    let mut other = images[0].clone();
    other.id = id();
    images[0].locked = true;
    let fixed = Point::new(420., 135.);
    images[0].center = fixed;
    images.push(other);
    frame(&ctx, &mut s, vec![]);
    s.auto_arrange();
    for _ in 0..500 {
        s.poll(&ctx);
        if !s.arranging {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(!s.arranging);
    let images = &s.editor.as_ref().unwrap().board.images;
    assert_eq!(images[0].center, fixed);
    assert!(images[1].center.x >= fixed.x + images[0].size.x);
}

#[test]
fn canvas_bulk_locks_only_current_images_and_undo_restores_mixed_locks() {
    let (ctx, mut s) = scene();
    let mut later = s.selected_image().unwrap();
    later.id = id();
    let mut fixed = later.clone();
    fixed.id = id();
    fixed.locked = true;
    s.editor.as_mut().unwrap().board.images.push(fixed);
    let click = |s: &mut Studio, label: &str| {
        frame(&ctx, s, vec![]);
        let output = frame(&ctx, s, vec![]);
        let at = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(t) if t.galley.job.text == label => {
                    Some(t.pos + t.galley.rect.center().to_vec2())
                }
                _ => None,
            })
            .expect("canvas action visible");
        click_control(&ctx, s, at);
    };
    let locks = |s: &Studio| {
        s.editor
            .as_ref()
            .unwrap()
            .board
            .images
            .iter()
            .map(|i| i.locked)
            .collect::<Vec<_>>()
    };
    click(&mut s, "Lock all");
    assert_eq!(locks(&s), [true, true]);
    s.editor.as_mut().unwrap().undo();
    assert_eq!(locks(&s), [false, true]);
    s.editor.as_mut().unwrap().redo();
    let id = later.id.clone();
    s.edit(Edit::Add(vec![later]));
    let to = Point::new(80., 120.);
    s.edit(Edit::Move { id, to });
    assert_eq!(s.editor.as_ref().unwrap().board.images[2].center, to);
    assert_eq!(locks(&s), [true, true, false]);
    click(&mut s, "Unlock all");
    assert_eq!(locks(&s), [false, false, false]);
    s.editor.as_mut().unwrap().undo();
    assert_eq!(locks(&s), [true, true, false]);
}
