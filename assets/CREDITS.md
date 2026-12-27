# Screenshot photograph credits

The reference photographs shown in `stillotter-studio.png` and `stillotter-boards.png` are used under **Creative Commons Attribution 4.0 International (CC BY 4.0)**. The photographs retain that licence; the application's GPL-3.0-only licence does not replace their terms.

| Photograph | Photographer / required attribution | Source and licence |
| --- | --- | --- |
| *Venice MAN 264B head of Athena 03.jpg* | **Mark Landon** ([Choliamb](https://commons.wikimedia.org/wiki/User:Choliamb)) | [Wikimedia Commons source](https://commons.wikimedia.org/wiki/File:Venice_MAN_264B_head_of_Athena_03.jpg) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| *Head of Mars (Torlonia MT 104) 01.jpg* | **Mark Landon / Wikimedia Commons** ([Choliamb](https://commons.wikimedia.org/wiki/User:Choliamb)) | [Wikimedia Commons source](https://commons.wikimedia.org/wiki/File:Head_of_Mars_(Torlonia_MT_104)_01.jpg) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| *Socratesportraithead.jpg* | **Aleksandr Kucherov** ([SashaCoachman](https://commons.wikimedia.org/wiki/User:SashaCoachman)) | [Wikimedia Commons source](https://commons.wikimedia.org/wiki/File:Socratesportraithead.jpg) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |

Licences and attribution fields were checked against Wikimedia Commons image metadata on **6 December 2026**. The sculptures depicted are ancient works; the credits above identify the photographers of these particular images. No endorsement by the photographers is implied.

## Changes made for display

The studio screenshot shows the photographs resized and slightly rotated on a demonstration board. Working display textures are reduced by StillOtter; the source photographs are not repainted or AI-generated. Library previews additionally show hue-filter variations to illustrate different board appearances. The screenshots are captures of the actual native interface, not composited interface mockups.

The downloaded photographs and demonstration board are not bundled into the application, and StillOtter does not fetch them at runtime. Source URLs, original dimensions and file hashes are recorded in [screenshot-sources.json](screenshot-sources.json).

## Reproducing screenshots

1. Obtain the three photographs from the source pages above, observing the linked licence terms.
2. Create a local board with exactly three references, arrange them, and export a portable `.moodboard` file. Keep the credits with any redistributed documentation.
3. On an isolated X11 display, build and run the documentation example:

   ```sh
   cargo build --release --locked -j 1 --example readme_screenshots
   env -u WAYLAND_DISPLAY \
     STILLOTTER_SMOKE_SCREENSHOT=/tmp/stillotter-studio.png \
     ./target/release/examples/readme_screenshots /path/to/reference-board.moodboard
   ```

   Set `STILLOTTER_SMOKE_SCENE=library` to capture the board browser instead. The example uses a disposable library and preserves a selected reference while replacing the default generated smoke artwork with the supplied local board. It does not change normal application startup or the user's library.
