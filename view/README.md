# xcy-view

Image viewer and quick editor. Part of [xcyOS apps](../README.md), the app set of the xcyOS desktop
(xcywm + xcyshell). It works on any Wayland compositor, xcyshell not required.

| neutral look (`plain`) | pixel look (`xcyshell`) |
|---|---|
| ![xcy-view in the neutral look](../assets/view/plain.png) | ![xcy-view in the pixel look](../assets/view/pixel.png) |

## What it does

- PNG, JPEG, GIF and WebP (animated too), BMP, ICO, TGA, PNM; the neighbours decode ahead.
- Fit, actual size, zoom to the cursor with sharp pixels, pan; the theme's background, black or
  light, a checkerboard under transparent pictures.
- Rotate, flip, crop, undo; save over the file or as a new one (through xcy-files' dialog when it
  is installed).
- A slideshow, full screen, file details, copy to the clipboard, to the trash, «set as wallpaper».

## Install

On xcyOS it comes with the desktop (`xbps-install xcy-apps`). From source, at the top of this
repository: `cargo build --release -p xcy-view`.

## Credits

Forked from [neri-view](https://github.com/HamzaAkramv15/neri-view) by Hamza Akram, itself built on
[yami-view](https://github.com/Trendorin/yami-view) by Trendorin. MIT, see [LICENSE](LICENSE).
