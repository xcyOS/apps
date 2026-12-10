# xcy-shot

Screenshots, marks, colour picker, text and QR from the screen. Part of [xcyOS-apps](../README.md), the app set of the xcyOS desktop
(xcywm + xcyshell). It works on any Wayland compositor, xcyshell not required.

| neutral look (`plain`) | pixel look (`xcyshell`) |
|---|---|
| ![xcy-shot in the neutral look](../assets/shot/plain.png) | ![xcy-shot in the pixel look](../assets/shot/pixel.png) |

## What it does

- An area (with the overlay), the focused window (on niri, taken by niri itself, rounded corners and all) or a whole screen (instant, no overlay), on every monitor at once, HiDPI and fractional
  scales included (1.25 cuts exactly what you selected).
- Marks: pen, frame, arrow, marker, mosaic to hide things, numbered dots, in six colours and three
  widths; undo and redo.
- A colour picker with a loupe: the colour under the cursor as `#rrggbb` into the clipboard.
- Text from the selection (tesseract, English and Russian on the same picture) and QR codes (zbar)
  into the clipboard.
- Copy, save into a folder, or «save as» through xcy-files' dialog (or zenity); a notification with
  a thumbnail and «open» and «folder» buttons.

## Install

On xcyOS it comes with the desktop (`xbps-install xcy-apps`). From source, at the top of this
repository: `cargo build --release -p xcy-shot`.

Runtime: wl-clipboard, tesseract (optional), zbar (optional).

## Credits

Forked from [neri-shot](https://github.com/HamzaAkramv15/neri-shot) by Hamza Akram, itself built on
[yami-shot](https://github.com/Trendorin/yami-shot) by Trendorin. MIT, see [LICENSE](LICENSE).
