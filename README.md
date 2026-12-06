# StillOtter

A private, local-first mood board studio, written in native Rust. Gather references, arrange them freely and keep the part of each image that matters.

No accounts, cloud storage or remote image fetching. Your boards and images stay on your computer.

![StillOtter image studio with Creative Commons sculpture photographs](assets/stillotter-studio.png)

*Reference photographs by Mark Landon and Aleksandr Kucherov, CC BY 4.0, via Wikimedia Commons. [Full credits, sources and display changes](assets/CREDITS.md).*

## Features

- Open multiple PNG, JPEG, WebP, GIF (first frame) or BMP images, or paste a copied image/screenshot.
- Move, rotate and resize references, with front/back layer ordering.
- Draw non-destructive lasso cutouts that remain aligned after rotation and resizing; reset them at any time.
- Adjust grayscale, hue, saturation, contrast and brightness independently per image.
- Browse boards with thumbnail previews, create, rename, import, export and close boards.
- Quiet background autosave after a 30-second editing pause, without disabling editing.
- Export portable `.moodboard` files with original image bytes embedded. Import always creates a copy; exports never overwrite an existing file.
- Delete boards with a named confirmation, local trash and Undo delete.
- Pan and zoom with mouse/keyboard controls, plus an image-only focus mode.
- Undo/redo for 40 editing steps; immutable source image assets are shared between snapshots.

![StillOtter board library with Creative Commons reference photographs](assets/stillotter-boards.png)

*[Photograph credits and licences](assets/CREDITS.md).*

## Linux input limitations

StillOtter is currently tested on Linux. The locked window backend is winit 0.30.13:

- **Native Wayland file drops are unavailable**, including on Sway. Use Add images, Import board or Paste image. X11 file-drop handling is implemented, but actual file-manager Xdnd transfer has not been verified.
- **Linux OS-native trackpad pinch is unavailable** in this backend. Use Ctrl+wheel, ordinary mouse-wheel zoom or the visible zoom buttons. Precise trackpad scrolling is handled as panning.
- Touchscreen pan/pinch handlers are tested with synthetic events, not physical touch hardware. Cross-application clipboard transfer, physical trackpad scrolling and graphical chooser interaction remain manually unverified.

The normal application keeps automatic backend selection. To explicitly try X11/XWayland, run `env -u WAYLAND_DISPLAY ./target/release/stillotter` while `DISPLAY` is available. Native rendering was verified in X11, including an isolated virtual display; that does not establish end-to-end desktop drag/drop support.

## Build and run

Requires Rust 1.94 or newer, `pkg-config`, and the X11/Wayland and OpenGL development libraries for your Linux distribution. File chooser dialogs use `zenity`. Wayland image paste uses `wl-paste` from `wl-clipboard`, with an X11 clipboard fallback.

```sh
git clone https://github.com/dustyghost/StillOtter.git
cd StillOtter
cargo build --release --locked -j 1
./target/release/stillotter
```

The repository contains source and synthetic screenshots, not prebuilt binaries. One compiler job is recommended on machines with limited memory. The Rust library package retains its original internal name, `stillroom`; the application binary and visible name are StillOtter.

## Controls

| Action | Control |
| --- | --- |
| Add references | Add images, Paste image or Ctrl+V |
| Manage boards | Boards opens the library; Board menu contains New, Import, Rename and Close |
| Save portable file | Save file or Ctrl+S |
| Move an image | Drag the image |
| Resize / rotate | Corner handles / round handle above the selection |
| Keep part of an image | Draw lasso, trace the part to keep, then release |
| Restore original outline | Reset cutout |
| Pan | Space+drag, middle drag, or precise trackpad scroll |
| Zoom | Mouse wheel at pointer, Ctrl+wheel, +/−, or visible controls |
| Fit / reset zoom | 0 or Fit board / click the zoom percentage |
| Focus mode | F; F or Esc returns, as does double-click/double-tap |
| Nudge selection | Arrow keys; Shift moves by 10 board units |
| Pan without a selection | Arrow keys |
| Undo / redo | Ctrl+Z / Ctrl+Shift+Z |
| Remove reference | Delete or Backspace |
| Cancel / deselect | Esc |

Focus mode hides panels, toolbars, grid and selection handles. Dragging pans rather than edits. Text fields retain normal keyboard editing and paste. With image-only clipboards, the Linux shortcut bridge handles Ctrl+V on key release because egui-winit consumes the press for text paste; Paste image performs the same action.

## Boards, saving and privacy

The local library is `$XDG_DATA_HOME/stillroom`, defaulting to `~/.local/share/stillroom`. Override it with `STILLROOM_DATA_DIR` for a separate or disposable library. The internal storage name, `.moodboard` extension and version-1 `stillroom` format identifier are retained for compatibility with earlier Stillroom boards. No migration is required.

Autosave runs after 30 seconds without an edit and stays in the background. Save locally can also be requested manually. Switching or closing waits for the latest edits, including changes made during an earlier save. Failed writes keep the open board available and report an error. Keep portable backups, and avoid editing the same local board in two application instances at once.

Delete board on a library card opens a confirmation naming the board. Confirming moves it into the library's `.trash` folder; source images and portable exports are untouched. Undo delete restores the most recent deletion during the current session without overwriting an existing file. Older trash files can be recovered with Import board. Cached thumbnails are retained for restore; no automatic trash purge is performed.

Files are versioned and validated before use. Local writes use a temporary file, sync and atomic replacement. Raster decoding is bounded. Limits are 100 references, 20 MB per source image, 64 MB total embedded image data and 256 MB for a portable JSON file. Working textures are reduced to 1280 px, or 768 px above 24 references; original image bytes remain unchanged in saved files. Large boards can still use substantial memory.

## Verification

```sh
cargo fmt --check
cargo test --release --locked -j 1 -- --test-threads=1
```

The current suite has 30 tests covering model/history, image-local geometry, rotated/scaled lasso input, filters, layer ordering, keyboard focus, anchored zoom, synthetic touch input, focus mode, quiet autosave scheduling, concurrent-edit/save ordering, safe switching/closing, deletion confirmation and restore, malformed files, legacy formats, previews and portable image independence.

Native OpenGL rendering and actual window titles were checked with generated assets on an isolated X11 virtual display at 944 × 1022 pixels / 175% scaling and 1440 × 900 / 100%. Tests use disposable directories, not personal boards. These checks do not replace physical device or desktop-protocol testing.

For a generated native smoke scene:

```sh
env -u WAYLAND_DISPLAY \
  STILLROOM_SMOKE_SCREENSHOT=/tmp/stillotter-smoke.png \
  ./target/release/stillotter --smoke-test
```

The smoke entry point requires explicit X11 because this Wayland backend cannot guarantee hidden windows. It creates an invisible, inactive window and a disposable library, captures its native framebuffer, then exits. `STILLROOM_SMOKE_SCENE` accepts `empty`, `selected`, `unselected`, `library`, `focus` and `delete`; `STILLROOM_SMOKE_SIZE` accepts sizes such as `1440x900`.

## Structure

| Module | Responsibility |
| --- | --- |
| `domain.rs` | Versioned boards, validation, image-local transforms and polygon geometry |
| `commands.rs` | Transactional editing, bounded history and shared original assets |
| `imaging.rs` | Bounded raster decoding, filters, alpha masks and previews |
| `persistence.rs` | Local library, portable files and atomic writes |
| `trash.rs` | Reversible board deletion and restore without overwriting files |
| `viewport.rs` | Framework-independent pan/zoom and resize geometry |
| `app.rs`, `app/jobs.rs` | Application state, background jobs and safe transitions |
| `app/design.rs`, `app/workspace.rs` | Design tokens, controls, tool groups and empty canvas |
| `app/canvas.rs`, `app/panels.rs` | Native input/rendering, inspector, library and dialogs |
| `dialogs.rs`, `clipboard.rs` | Linux file chooser and clipboard ingress |
| `tests/core.rs`, `app/tests.rs` | Core integration and synthetic UI/controller tests |

## Licence

Copyright (C) 2026 dustyghost and contributors.

StillOtter is licensed under the **GNU General Public License version 3 only (GPL-3.0-only)**, matching SketchOtter. See [LICENSE](LICENSE) for the full terms. This software is provided without warranty. Third-party dependencies retain their respective licences. The reference photographs in the README screenshots are separately licensed CC BY 4.0; see [photograph credits](assets/CREDITS.md).
