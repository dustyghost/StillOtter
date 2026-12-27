use std::{io::Cursor, path::PathBuf, sync::Arc};
use stillotter::{
    commands::{Edit, Editor},
    domain::*,
    imaging,
    persistence::{self, Library},
    viewport::*,
};
fn temp() -> PathBuf {
    let p = std::env::temp_dir().join(format!("stillotter-test-{}", id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}
fn reference() -> Reference {
    let mut img = image::RgbaImage::from_pixel(48, 32, image::Rgba([210, 85, 35, 255]));
    for y in 8..24 {
        for x in 12..36 {
            img.put_pixel(x, y, image::Rgba([30, 130, 220, 255]));
        }
    }
    let mut bytes = Cursor::new(vec![]);
    img.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    Reference {
        id: id(),
        name: "Synthetic reference.png".into(),
        data: Arc::new(bytes.into_inner()),
        center: Point::new(100., 200.),
        size: Point::new(480., 320.),
        angle: 0.7,
        locked: false,
        clip: None,
        filters: Filters::default(),
    }
}
fn board() -> Board {
    let mut b = Board::new("Sculpt references");
    b.images.push(reference());
    b
}
#[test]
fn rotated_scaled_geometry_and_lasso_stay_local() {
    let mut i = reference();
    let q = Point::new(0.21, 0.78);
    let roundtrip = i.world_to_local(i.local_to_world(q));
    assert!(roundtrip.distance(q) < 0.0001);
    i.clip = Some(vec![
        Point::new(0.1, 0.1),
        Point::new(0.9, 0.1),
        Point::new(0.9, 0.9),
        Point::new(0.1, 0.9),
    ]);
    assert!(i.contains(i.local_to_world(q)));
    assert!(!i.contains(i.local_to_world(Point::new(0.01, 0.01))));
    i.angle += 1.2;
    i.size = Point::new(250., 700.);
    assert!(i.contains(i.local_to_world(q)));
}
#[test]
fn resize_preserves_aspect_and_zoom_anchor() {
    let i = reference();
    let size = resized(
        &i,
        i.local_to_world(Point::new(1., 1.)),
        i.local_to_world(Point::new(1.5, 1.5)),
    );
    assert!((size.x / size.y - i.size.x / i.size.y).abs() < 0.0001);
    let mut v = Viewport::default();
    v.offset = Point::new(70., -22.);
    let anchor = Point::new(340., 250.);
    let before = v.world(anchor);
    v.zoom_at(2., anchor);
    assert!(before.distance(v.world(anchor)) < 0.0001);
}
#[test]
fn commands_are_transactional_and_undoable() {
    let b = board();
    let id = b.images[0].id.clone();
    let original = b.images[0].center;
    let asset = b.images[0].data.clone();
    let mut e = Editor::new(b);
    e.execute(Edit::Move {
        id: id.clone(),
        to: Point::new(700., 600.),
    })
    .unwrap();
    assert!(e.dirty);
    assert!(Arc::ptr_eq(&asset, &e.board.images[0].data));
    e.undo();
    assert_eq!(e.board.images[0].center, original);
    e.redo();
    assert_eq!(e.board.images[0].center.x, 700.);
    let rev = e.revision;
    assert!(
        e.execute(Edit::Transform {
            id,
            center: original,
            size: Point::new(-1., 3.),
            angle: 0.
        })
        .is_err()
    );
    assert_eq!(e.revision, rev);
    assert_eq!(e.board.images[0].center.x, 700.);
}
#[test]
fn layers_removal_filters_and_clip_undo() {
    let mut b = board();
    let mut other = reference();
    other.id = id();
    b.images.push(other);
    let first = b.images[0].id.clone();
    let mut e = Editor::new(b);
    e.execute(Edit::Front(first.clone())).unwrap();
    assert_eq!(e.board.images[1].id, first);
    e.execute(Edit::Back(first.clone())).unwrap();
    assert_eq!(e.board.images[0].id, first);
    e.execute(Edit::Filters {
        id: first.clone(),
        value: Filters {
            grayscale: 1.,
            ..Default::default()
        },
    })
    .unwrap();
    e.execute(Edit::Clip {
        id: first.clone(),
        points: Some(vec![
            Point::new(0., 0.),
            Point::new(1., 0.),
            Point::new(0., 1.),
        ]),
    })
    .unwrap();
    e.execute(Edit::Remove(first.clone())).unwrap();
    assert_eq!(e.board.images.len(), 1);
    e.undo();
    assert!(e.board.images[0].clip.is_some());
    assert_eq!(e.board.images[0].filters.grayscale, 1.);
}
#[test]
fn masks_and_filters_are_non_destructive() {
    let i = reference();
    let base = imaging::decode(&i.data).unwrap();
    let clip = vec![
        Point::new(0.2, 0.2),
        Point::new(0.8, 0.2),
        Point::new(0.8, 0.8),
        Point::new(0.2, 0.8),
    ];
    let filtered = imaging::filtered(
        &base,
        Filters {
            grayscale: 1.,
            ..Default::default()
        },
        Some(&clip),
    );
    assert_eq!(filtered.get_pixel(0, 0)[3], 0);
    let p = filtered.get_pixel(24, 16);
    assert_eq!(p[3], 255);
    assert_eq!(p[0], p[1]);
    assert_eq!(p[1], p[2]);
    assert_eq!(base.get_pixel(0, 0)[3], 255);
    assert_ne!(
        imaging::filtered(
            &base,
            Filters {
                hue: 120.,
                ..Default::default()
            },
            None
        ),
        base
    );
    assert_eq!(imaging::filtered(&base, Filters::default(), None), base);
}
#[test]
fn portable_roundtrip_import_copy_and_preview() {
    let dir = temp();
    let b = board();
    let path = dir.join("board.moodboard");
    persistence::write_board(&path, &b, false).unwrap();
    let loaded = persistence::read_board(&path).unwrap();
    assert_eq!(*loaded.images[0].data, *b.images[0].data);
    assert_eq!(loaded.images[0].angle, b.images[0].angle);
    let copy = loaded.imported_copy();
    assert_ne!(copy.id, b.id);
    assert_ne!(copy.images[0].id, b.images[0].id);
    let preview = imaging::preview(&b);
    assert_eq!(preview.dimensions(), (320, 200));
    assert!(preview.pixels().any(|p| p[0] > 100));
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn safe_writes_refuse_export_overwrite_and_preserve_original() {
    let dir = temp();
    let path = dir.join("board.moodboard");
    let b = board();
    persistence::write_board(&path, &b, false).unwrap();
    let before = std::fs::read(&path).unwrap();
    let mut changed = b.clone();
    changed.name = "Changed".into();
    assert!(persistence::write_board(&path, &changed, false).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    changed.images[0].size.x = f32::NAN;
    assert!(persistence::write_board(&path, &changed, true).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn local_library_reload_switch_and_storage_failure() {
    let dir = temp();
    let mut lib = Library::open(dir.clone()).unwrap();
    let a = board();
    let mut b = board();
    b.name = "Second board".into();
    lib.save(&a).unwrap();
    lib.save(&b).unwrap();
    let reopened = Library::open(dir.clone()).unwrap();
    assert_eq!(reopened.entries.len(), 2);
    for entry in &reopened.entries {
        assert!(entry.preview.exists());
        assert_eq!(persistence::read_board(&entry.path).unwrap().id, entry.id);
    }
    let notdir = dir.join("not-a-directory");
    std::fs::write(&notdir, b"keep me").unwrap();
    assert!(persistence::write_board(&notdir.join("board"), &a, true).is_err());
    assert_eq!(std::fs::read(notdir).unwrap(), b"keep me");
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn malformed_untrusted_files_rejected() {
    let dir = temp();
    let path = dir.join("bad.moodboard");
    let mut b = board();
    b.version = 99;
    std::fs::write(&path, serde_json::to_vec(&b).unwrap()).unwrap();
    assert!(persistence::read_board(&path).is_err());
    b.version = VERSION;
    b.id = "../../escape".into();
    assert!(b.validate().is_err());
    b.id = id();
    b.images[0].clip = Some(vec![Point::new(-1., 0.); 3]);
    assert!(b.validate().is_err());
    b.images[0].clip = None;
    b.images[0].data = Arc::new(b"https://example.com/image.png".to_vec());
    std::fs::write(&path, serde_json::to_vec(&b).unwrap()).unwrap();
    assert!(persistence::read_board(&path).is_err());
    std::fs::write(&path, b"{invalid").unwrap();
    assert!(persistence::read_board(&path).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn raster_cutout_matches_even_odd_geometry_for_concave_shape() {
    let shape = vec![
        Point::new(0.12, 0.11),
        Point::new(0.91, 0.17),
        Point::new(0.59, 0.49),
        Point::new(0.88, 0.92),
        Point::new(0.14, 0.84),
        Point::new(0.36, 0.44),
    ];
    let image = image::RgbaImage::from_pixel(53, 47, image::Rgba([150, 100, 70, 255]));
    let masked = imaging::filtered(&image, Filters::default(), Some(&shape));
    for (x, y, p) in masked.enumerate_pixels() {
        assert_eq!(
            p[3] > 0,
            point_in_polygon(
                Point::new((x as f32 + 0.5) / 53., (y as f32 + 0.5) / 47.),
                &shape
            )
        );
    }
}
#[test]
fn clipboard_rgba_becomes_an_embedded_editable_png() {
    let bytes = vec![
        210, 50, 40, 255, 20, 130, 200, 120, 40, 200, 90, 255, 200, 180, 70, 255,
    ];
    let pasted =
        stillotter::clipboard::from_rgba(2, 2, bytes.clone(), Point::new(90., 70.)).unwrap();
    assert_eq!(imaging::decode(&pasted.data).unwrap().into_raw(), bytes);
    assert_eq!(pasted.center, Point::new(90., 70.));
    let mut editor = Editor::new(Board::new("Pasted reference"));
    editor.execute(Edit::Add(vec![pasted])).unwrap();
    assert_eq!(editor.board.images.len(), 1);
    editor.undo();
    assert!(editor.board.images.is_empty());
    editor.redo();
    assert_eq!(editor.board.images.len(), 1);
    assert!(stillotter::clipboard::from_rgba(2, 2, vec![0; 3], Point::default()).is_err());
    assert!(stillotter::clipboard::from_rgba(0, 2, vec![], Point::default()).is_err());
}
#[test]
fn portable_board_survives_moving_the_original_image() {
    let dir = temp();
    let original = reference();
    let source = dir.join("original.png");
    std::fs::write(&source, &*original.data).unwrap();
    let embedded = imaging::from_file(&source, Point::default()).unwrap();
    let expected = embedded.data.clone();
    let mut b = Board::new("Portable independent board");
    b.images.push(embedded);
    let path = dir.join("portable.moodboard");
    persistence::write_board(&path, &b, false).unwrap();
    std::fs::rename(&source, dir.join("moved-original.png")).unwrap();
    assert!(!source.exists());
    let reopened = persistence::read_board(&path).unwrap();
    assert_eq!(*reopened.images[0].data, *expected);
    assert!(imaging::decode(&reopened.images[0].data).is_ok());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn legacy_stillroom_v1_board_opens_edits_and_imports_after_rebrand() {
    let dir = temp();
    let png = reference().data;
    let legacy = serde_json::json!({"format":"stillroom","version":1,"id":"legacy-board","name":"Original board","updated":1,"images":[{"id":"legacy-image","name":"original.png","data":*png,"center":{"x":0.0,"y":0.0},"size":{"x":480.0,"y":320.0},"angle":0.7,"clip":null,"filters":{"grayscale":0.0,"hue":0.0,"saturation":1.0,"contrast":1.0,"brightness":1.0}}]});
    let old = dir.join("original.moodboard");
    std::fs::write(&old, serde_json::to_vec(&legacy).unwrap()).unwrap();
    let original_bytes = std::fs::read(&old).unwrap();
    let opened = persistence::read_board(&old).unwrap();
    assert_eq!(opened.name, "Original board");
    let imported = opened.clone().imported_copy();
    assert_ne!(imported.id, opened.id);
    assert_ne!(imported.images[0].id, opened.images[0].id);
    let mut editor = Editor::new(opened);
    editor
        .execute(Edit::Move {
            id: "legacy-image".into(),
            to: Point::new(40., 60.),
        })
        .unwrap();
    let new = dir.join("stillotter-export.moodboard");
    persistence::write_board(&new, &editor.board, false).unwrap();
    let reopened = persistence::read_board(&new).unwrap();
    assert_eq!(reopened.format, "stillroom");
    assert_eq!(reopened.version, 1);
    assert_eq!(reopened.images[0].center, Point::new(40., 60.));
    assert_eq!(*reopened.images[0].data, *png);
    assert_eq!(std::fs::read(&old).unwrap(), original_bytes);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn deleting_and_restoring_a_board_is_reversible_and_does_not_touch_exports() {
    let dir = temp();
    let mut lib = Library::open(dir.clone()).unwrap();
    let board = board();
    lib.save(&board).unwrap();
    let entry = lib.entries[0].clone();
    let export = dir.join("portable-backup.json");
    persistence::write_board(&export, &board, false).unwrap();
    let exported = std::fs::read(&export).unwrap();
    let receipt = stillotter::trash::move_to_trash(&dir, &entry).unwrap();
    assert!(!entry.path.exists());
    assert!(receipt.trashed.exists());
    assert!(Library::open(dir.clone()).unwrap().entries.is_empty());
    assert_eq!(std::fs::read(&export).unwrap(), exported);
    stillotter::trash::restore(&receipt).unwrap();
    assert_eq!(persistence::read_board(&entry.path).unwrap().id, board.id);
    assert!(!receipt.trashed.exists());
    assert_eq!(std::fs::read(&export).unwrap(), exported);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn undo_delete_never_overwrites_an_existing_board_and_failed_trash_keeps_data() {
    let dir = temp();
    let mut lib = Library::open(dir.clone()).unwrap();
    lib.save(&board()).unwrap();
    let entry = lib.entries[0].clone();
    let receipt = stillotter::trash::move_to_trash(&dir, &entry).unwrap();
    std::fs::write(&entry.path, b"keep this newer file").unwrap();
    assert!(stillotter::trash::restore(&receipt).is_err());
    assert_eq!(std::fs::read(&entry.path).unwrap(), b"keep this newer file");
    assert!(receipt.trashed.exists());
    std::fs::remove_file(&entry.path).unwrap();
    stillotter::trash::restore(&receipt).unwrap();
    std::fs::remove_dir_all(dir.join(".trash")).unwrap();
    std::fs::write(dir.join(".trash"), b"not a directory").unwrap();
    let before = std::fs::read(&entry.path).unwrap();
    assert!(stillotter::trash::move_to_trash(&dir, &entry).is_err());
    assert_eq!(std::fs::read(&entry.path).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn repeated_local_save_replaces_atomically_and_unicode_export_reopens() {
    let dir = temp().join("Artist space 日本語");
    let mut library = Library::open(dir.clone()).unwrap();
    let mut b = board();
    library.save(&b).unwrap();
    b.name = "Updated étude".into();
    b.images[0].center = Point::new(-78., 199.);
    library.save(&b).unwrap();
    let reopened = Library::open(dir.clone()).unwrap();
    assert_eq!(reopened.entries.len(), 1);
    let loaded = persistence::read_board(&reopened.entries[0].path).unwrap();
    assert_eq!(loaded.name, b.name);
    assert_eq!(loaded.images[0].center, b.images[0].center);
    let export = dir.join("Reference étude 日本語.moodboard");
    persistence::write_board(&export, &loaded, false).unwrap();
    assert_eq!(
        persistence::read_board(&export).unwrap().images[0].data,
        b.images[0].data
    );
    std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

#[test]
fn auto_arrangement_uses_visible_alpha_lasso_and_rotated_bounds() {
    use stillotter::arrangement;
    let mut image = image::RgbaImage::from_pixel(100, 100, image::Rgba([0, 0, 0, 0]));
    for y in 10..90 {
        for x in 70..90 {
            image.put_pixel(x, y, image::Rgba([200, 100, 50, 255]));
        }
    }
    let mut bytes = Cursor::new(vec![]);
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    let mut a = reference();
    a.data = Arc::new(bytes.into_inner());
    a.size = Point::new(1000., 1000.);
    a.angle = 0.;
    let alpha = imaging::visible_bounds(&a).unwrap().unwrap();
    assert!((alpha.width() - 200.).abs() < 0.01);
    assert!((alpha.height() - 800.).abs() < 0.01);
    a.clip = Some(vec![
        Point::new(0.75, 0.2),
        Point::new(0.85, 0.2),
        Point::new(0.85, 0.8),
        Point::new(0.75, 0.8),
    ]);
    a.angle = std::f32::consts::FRAC_PI_2;
    let clipped = imaging::visible_bounds(&a).unwrap().unwrap();
    assert!((clipped.width() - 600.).abs() < 0.01);
    assert!((clipped.height() - 100.).abs() < 0.01);
    let items = vec![
        ("a".into(), clipped),
        ("b".into(), clipped),
        ("c".into(), clipped),
    ];
    let layout = arrangement::pack(&items, 2., 20.).unwrap();
    let again = arrangement::pack(&items, 2., 20.).unwrap();
    assert_eq!(layout.centers, again.centers);
    let bounds: Vec<_> = layout
        .centers
        .iter()
        .map(|(_, p)| arrangement::Bounds {
            min: Point::new(p.x + clipped.min.x, p.y + clipped.min.y),
            max: Point::new(p.x + clipped.max.x, p.y + clipped.max.y),
        })
        .collect();
    for (n, a) in bounds.iter().enumerate() {
        for b in &bounds[n + 1..] {
            assert!(
                a.max.x + 19.99 <= b.min.x
                    || b.max.x + 19.99 <= a.min.x
                    || a.max.y + 19.99 <= b.min.y
                    || b.max.y + 19.99 <= a.min.y
            );
        }
    }
    assert!(
        layout.bounds.width() * layout.bounds.height() < 800_000.,
        "Visible area should pack much tighter than the three 1000 × 1000 source rectangles"
    );
    let mask = imaging::AlphaMask::from_image(&image);
    assert!(!mask.contains(Point::new(0.2, 0.5)));
    assert!(mask.contains(Point::new(0.8, 0.5)));
    assert!(arrangement::pack(&[], 1., 20.).is_err());
}

#[test]
fn auto_arrangement_is_one_transaction_and_preserves_image_edits() {
    let mut b = board();
    let mut second = reference();
    second.id = id();
    b.images.push(second);
    let old = b.clone();
    let mut editor = Editor::new(b);
    editor
        .execute(Edit::Arrange(
            old.images
                .iter()
                .enumerate()
                .map(|(n, i)| (i.id.clone(), Point::new(n as f32 * 700., 0.)))
                .collect(),
        ))
        .unwrap();
    assert_eq!(editor.revision, 1);
    for (a, b) in editor.board.images.iter().zip(&old.images) {
        assert_eq!(a.id, b.id);
        assert_eq!(a.angle, b.angle);
        assert_eq!(a.size, b.size);
        assert_eq!(a.filters, b.filters);
        assert_eq!(a.clip, b.clip);
        assert_eq!(a.data, b.data);
    }
    editor.undo();
    for (a, b) in editor.board.images.iter().zip(&old.images) {
        assert_eq!(a.center, b.center);
    }
    editor.redo();
    let revision = editor.revision;
    assert!(
        editor
            .execute(Edit::Arrange(vec![(
                old.images[0].id.clone(),
                Point::new(f32::NAN, 0.)
            )]))
            .is_err()
    );
    assert_eq!(editor.revision, revision);
    assert!(
        editor
            .execute(Edit::Arrange(vec![("missing".into(), Point::default())]))
            .is_err()
    );
    assert_eq!(editor.revision, revision);
}

#[test]
fn lock_survives_save_and_rejects_transforms_without_history_changes() {
    let mut e = Editor::new(board());
    let id = e.board.images[0].id.clone();
    let mut legacy = serde_json::to_value(&e.board).unwrap();
    legacy["images"][0]
        .as_object_mut()
        .unwrap()
        .remove("locked");
    assert!(!serde_json::from_value::<Board>(legacy).unwrap().images[0].locked);
    e.execute(Edit::SetLocked {
        id: id.clone(),
        locked: true,
    })
    .unwrap();
    let path = temp().join("locked.moodboard");
    persistence::write_board(&path, &e.board, false).unwrap();
    assert!(persistence::read_board(&path).unwrap().images[0].locked);
    let to = Point::new(3., 4.);
    for edit in [
        Edit::Move { id: id.clone(), to },
        Edit::Transform {
            id: id.clone(),
            center: to,
            size: Point::new(200., 200.),
            angle: 1.,
        },
        Edit::Arrange(vec![(id.clone(), to)]),
    ] {
        assert!(e.execute(edit).is_err());
    }
    assert_eq!(e.revision, 1);
    e.undo();
    assert!(!e.board.images[0].locked);
    e.redo();
    assert!(e.board.images[0].locked);
}
