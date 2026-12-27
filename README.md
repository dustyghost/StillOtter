# StillOtter

A private, local-first mood board studio, written in native Rust. Gather references, arrange them freely and keep the part of each image that matters.

No accounts, cloud storage or remote image fetching. Your boards and images stay on your computer.

![StillOtter image studio with Creative Commons sculpture photographs](assets/stillotter-studio.png)

*Reference photographs by Mark Landon and Aleksandr Kucherov, CC BY 4.0, via Wikimedia Commons. [Full credits, sources and display changes](assets/CREDITS.md).*

## Features

- Open multiple PNG, JPEG, WebP, GIF (first frame) or BMP images, or paste a copied image/screenshot.
- Move, rotate and resize references, with front/back layer ordering.
- Auto arrange packs visible image bounds with a small gap, accounting for lasso cutouts, source transparency and rotation. It preserves image sizes, filters and layer order, and is undone in one step.
- Draw non-destructive lasso cutouts that remain aligned after rotation and resizing; reset them at any time.
- Adjust grayscale, hue, saturation, contrast and brightness independently per image. Reset beside each control restores only that setting; rotation has its own reset to 0°. All resets support undo/redo.
- Browse boards with thumbnail previews, create, rename, import, export and close boards.
- Quiet background autosave after a 30-second editing pause, without disabling editing.
- Export portable `.moodboard` files with original image bytes embedded. Import always creates a copy; exports never overwrite an existing file.
- Delete boards with a named confirmation, local trash and Undo delete.
- Pan and zoom with mouse/keyboard controls, plus an image-only focus mode.
- Undo/redo for 40 editing steps; immutable source image assets are shared between snapshots.

![StillOtter board library with Creative Commons reference photographs](assets/stillotter-boards.png)

*[Photograph credits and licences](assets/CREDITS.md).*

## Desktop platforms

StillOtter targets **Linux, Windows and macOS** with the same native Rust app and portable board format. The [Desktop builds workflow](https://github.com/dustyghost/StillOtter/actions/workflows/desktop.yml) compiles, tests and packages these targets on their native operating systems:

| Platform | Build | Desktop acceptance |
| --- | --- | --- |
| Linux x86_64 | Ubuntu 24.04, executable in `.tar.gz` | Native rendering checked on Linux; input limitations below |
| Windows x86_64 | Windows 2025 runner, `.exe` in `.zip` | Physical desktop, picker, clipboard and gestures still need hands-on testing |
| macOS Apple Silicon | macOS 15 runner, `.app` in `.zip` | Physical desktop, picker, clipboard and gestures still need hands-on testing |
| macOS Intel | macOS 15 Intel runner, `.app` in `.zip` | Physical desktop, picker, clipboard and gestures still need hands-on testing |

Successful workflow runs provide downloadable preview packages as Actions artifacts (sign-in required, retained for 14 days). Each package includes the licence, README, photograph credits and exact corresponding source. These are unsigned preview builds: Windows may show SmartScreen and macOS may require explicit approval in Privacy & Security. No signed installers or notarization are provided yet. The Linux CI executable targets Ubuntu 24.04 or a compatible newer system; build from source for older distributions. Mobile and browser builds are outside this desktop release.

## Linux input limitations

Linux is the platform with local native rendering checks. The locked window backend is winit 0.30.13:

- **Native Wayland file drops are unavailable**, including on Sway. Use Add images, Import board or Paste image. X11 file-drop handling is implemented, but actual file-manager Xdnd transfer has not been verified.
- **Linux OS-native trackpad pinch is unavailable** in this backend. Use Ctrl+wheel, ordinary mouse-wheel zoom or the visible zoom buttons. Precise trackpad scrolling is handled as panning.
- Touchscreen pan/pinch handlers are tested with synthetic events, not physical touch hardware. Cross-application clipboard transfer, physical trackpad scrolling and graphical chooser interaction remain manually unverified.

The normal application keeps automatic backend selection. To explicitly try X11/XWayland, run `env -u WAYLAND_DISPLAY ./target/release/stillotter` while `DISPLAY` is available. Native rendering was verified in X11, including an isolated virtual display; that does not establish end-to-end desktop drag/drop support.

## Build and run

Requires Rust 1.94 or newer and a desktop graphics driver supporting Vulkan (Linux), DirectX 12 (Windows) or Metal (macOS). OpenGL remains an optional compatibility renderer.

- **Linux:** install `pkg-config` and your distribution's X11/Wayland, xkbcommon (including xkbcommon-x11) and Vulkan runtime/driver libraries. OpenGL development libraries are needed when building the compatibility fallback. File chooser dialogs use `zenity`. Wayland image paste uses `wl-paste` from `wl-clipboard`, with an X11 clipboard fallback.
- **Windows:** install the Rust MSVC toolchain and Visual Studio C++ Build Tools with the Windows SDK. File dialogs and image clipboard use native Windows APIs; no Zenity or Linux utilities are needed.
- **macOS:** install Rust and Xcode Command Line Tools (`xcode-select --install`). File dialogs use native Cocoa panels through `rfd`; image paste uses the native clipboard. Shortcuts use Command on Mac. Build on each architecture for a native executable.

Build on the intended operating system:

```sh
git clone https://github.com/dustyghost/StillOtter.git
cd StillOtter
cargo build --release --locked -j 1
./target/release/stillotter
```

On Windows, run `.\target\release\stillotter.exe`; on macOS and Linux, run `./target/release/stillotter`. To package a build, Python 3.11 or newer is needed only for `python scripts/package.py --platform linux --arch x86_64` (select `windows` or `macos` and the actual build architecture as appropriate). Commit source changes before packaging so `source.tar.gz` matches the build. Packaging does not sign the app.

The repository contains source and Creative Commons screenshot assets; preview binaries are generated by Actions. One compiler job is recommended on machines with limited memory. The Rust library package retains its original internal name, `stillroom`; the application binary and visible name are StillOtter.

## Graphics renderer

StillOtter defaults to **wgpu**, using Vulkan on Linux, DirectX 12 on Windows and Metal on macOS. The app prints its selected renderer and adapter when started from a terminal. The renderer choice does not change board files or editing behavior.

Normal preview packages also include the OpenGL compatibility renderer. Choose it explicitly if the default cannot initialize on your graphics driver:

```sh
./target/release/stillotter --renderer=opengl
```

On Windows use `.\target\release\stillotter.exe --renderer=opengl`. For a packaged Mac app, run `StillOtter.app/Contents/MacOS/stillotter --renderer=opengl`. `--renderer=wgpu` explicitly selects the default. There is no silent fallback to OpenGL. Developers can omit the compatibility renderer with `cargo build --release --locked --no-default-features -j 1`; wgpu remains enabled.

On Linux, install the Vulkan loader and your GPU's Vulkan driver (for example `libvulkan1` and `mesa-vulkan-drivers` on Ubuntu for supported Mesa GPUs). The Linux OpenGL fallback retains its OpenGL driver requirement. Default rendering avoids macOS's deprecated OpenGL API; its fallback is provided for compatibility only.

## Controls

Use **Cmd** instead of **Ctrl** for paste, save, undo and redo on macOS. Visible shortcut hints follow the operating system.

| Action | Control |
| --- | --- |
| Add references | Add images, Paste image or Ctrl+V |
| Manage boards | Boards opens the library; Board menu contains New, Import, Rename and Close |
| Save portable file | Save file or Ctrl+S |
| Auto arrange | Auto arrange in the canvas toolbar; Undo restores the previous layout |
| Move an image | Drag the image |
| Lock or unlock the board’s current images | Choose **Lock all** or **Unlock all** in the canvas toolbar. New images stay movable. Undo restores the previous locks in one step. |
| Lock or unlock an image | Select it and toggle **Lock position**. Locking fixes its position, size and rotation. Drag or use arrow keys to pan and scroll to zoom. Auto arrange packs unlocked images beside locked ones. |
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

Auto arrange measures bounded raster previews (up to 768 px) to include transparency and cutouts; extremely fine edges can differ by about a preview pixel. It packs bounding rectangles, so irregular cutouts can retain space inside their outline. Fully transparent references are left in place. Measurements run in the background; if the board changes before they finish, the layout is discarded so edits are preserved.

## Boards, saving and privacy

Local libraries use each desktop's standard application data location:

| Platform | Local library |
| --- | --- |
| Linux | `$XDG_DATA_HOME/stillroom`, default `~/.local/share/stillroom` |
| Windows | `%LOCALAPPDATA%\StillOtter`, fallback `%USERPROFILE%\AppData\Local\StillOtter` |
| macOS | `~/Library/Application Support/StillOtter` |

Override with `STILLROOM_DATA_DIR` for a separate or disposable library. Use Save file and Import board to transfer boards between computers; original images are embedded, so source photo paths are unnecessary. The internal storage name, `.moodboard` extension and version-1 `stillroom` format identifier are retained for compatibility with earlier Stillroom boards. Linux storage is unchanged; existing boards need no migration.

Autosave runs after 30 seconds without an edit and stays in the background. Save locally can also be requested manually. Switching or closing waits for the latest edits, including changes made during an earlier save. Failed writes keep the open board available and report an error. Keep portable backups, and avoid editing the same local board in two application instances at once.

Delete board on a library card opens a confirmation naming the board. Confirming moves it into the library's `.trash` folder; source images and portable exports are untouched. Undo delete restores the most recent deletion during the current session without overwriting an existing file. Older trash files can be recovered with Import board. Cached thumbnails are retained for restore; no automatic trash purge is performed.

Files are versioned and validated before use. Local writes use a temporary file, sync and atomic replacement on all three platforms. No-overwrite export and Undo delete use hard links, supported by ordinary NTFS, APFS and Linux filesystems. Filesystems without hard-link support, such as FAT/exFAT removable drives, report an error; export to a local disk and copy the portable file to that drive. Existing files remain protected. Raster decoding is bounded. Limits are 100 references, 20 MB per source image, 64 MB total embedded image data and 256 MB for a portable JSON file. Working textures are reduced to 1280 px, or 768 px above 24 references; original image bytes remain unchanged in saved files. Large boards can still use substantial memory.

## Verification

```sh
cargo fmt --check
cargo test --release --locked -j 1 -- --test-threads=1
```

The current suite has 46 tests covering image locks, model/history, image-local geometry, rotated/scaled lasso input, filters, layer ordering, keyboard focus, anchored zoom, synthetic touch input, focus mode, quiet autosave scheduling, concurrent-edit/save ordering, safe switching/closing, deletion confirmation and restore, malformed files, legacy formats, previews, portable image independence, native data-directory rules, repeated replacement saves and Unicode filenames. The same suite runs on every CI platform; these tests never open file pickers or exercise the physical clipboard.

Earlier OpenGL rendering and actual window titles were checked with generated assets on an isolated X11 virtual display at 944 × 1022 pixels / 175% scaling and 1440 × 900 / 100%. Tests use disposable directories, not personal boards. The renderer workflow now checks actual wgpu/Vulkan and explicit OpenGL framebuffer capture for selected-image and focus scenes on an isolated Linux display, plus a build without the OpenGL feature. These software-rendered checks do not replace physical GPU, device or desktop-protocol testing. Native Metal/DX12 desktop rendering remains manually unverified.

For a generated native smoke scene:

```sh
env -u WAYLAND_DISPLAY \
  STILLROOM_SMOKE_SCREENSHOT=/tmp/stillotter-smoke.png \
  ./target/release/stillotter --smoke-test
```

On Linux, the smoke entry point requires explicit X11 because this Wayland backend cannot guarantee hidden windows. Native smoke capture has only been verified on Linux. It creates an invisible, inactive window and a disposable library, captures its native framebuffer, then exits. `STILLROOM_SMOKE_SCENE` accepts `empty`, `selected`, `unselected`, `library`, `focus`, `arranged` and `delete`; `STILLROOM_SMOKE_SIZE` accepts sizes such as `1440x900`.

## Structure

| Module | Responsibility |
| --- | --- |
| `domain.rs` | Versioned boards, validation, image-local transforms and polygon geometry |
| `commands.rs` | Transactional editing, bounded history and shared original assets |
| `imaging.rs` | Bounded raster decoding, filters, alpha masks and previews |
| `persistence.rs` | Local library, portable files and atomic writes |
| `trash.rs` | Reversible board deletion and restore without overwriting files |
| `arrangement.rs` | Compact packing of visible bounds, independent of UI and decoding |
| `viewport.rs` | Framework-independent pan/zoom and resize geometry |
| `app.rs`, `app/jobs.rs` | Application state, background jobs and safe transitions |
| `app/design.rs`, `app/workspace.rs` | Design tokens, controls, tool groups and empty canvas |
| `app/canvas.rs`, `app/panels.rs` | Native input/rendering, inspector, library and dialogs |
| `rendering.rs` | Shared wgpu default, explicit optional OpenGL selection and renderer diagnostics |
| `platform.rs`, `dialogs.rs`, `clipboard.rs` | Desktop conventions, platform file choosers and native clipboard ingress |
| `.github/workflows/desktop.yml`, `scripts/package.py` | Native OS test/build matrix and portable preview packaging |
| `tests/core.rs`, `app/tests.rs` | Core integration and synthetic UI/controller tests |

## Licence

Copyright (C) 2026 dustyghost and contributors.

StillOtter is licensed under the **GNU General Public License version 3 only (GPL-3.0-only)**, matching SketchOtter. See [LICENSE](LICENSE) for the full terms. This software is provided without warranty. Third-party dependencies retain their respective licences. The reference photographs in the README screenshots are separately licensed CC BY 4.0; see [photograph credits](assets/CREDITS.md).
