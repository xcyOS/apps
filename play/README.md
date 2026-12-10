# xcy-play

Video and music player on libmpv. Part of [xcyOS apps](../README.md), the app set of the xcyOS desktop
(xcywm + xcyshell). It works on any Wayland compositor, xcyshell not required.

| neutral look (`plain`) | pixel look (`xcyshell`) |
|---|---|
| ![xcy-play in the neutral look](../assets/play/plain.png) | ![xcy-play in the pixel look](../assets/play/pixel.png) |

## What it does

- Plays a file, a folder (as a playlist in natural name order) or a URL; music gets its cover.
- Remembers where you stopped, with the audio and subtitle tracks (forgotten after a year unopened).
- Speed, frame stepping, loop, a sharp «pixel» scaling for pixel art and old games, a frame saved as
  PNG into Pictures.
- Keeps the screen awake while playing, hides the cursor, shows the letterbox in the theme's colour.

## Install

On xcyOS it comes with the desktop (`xbps-install xcy-apps`). From source, at the top of this
repository: `cargo build --release -p xcy-play`.

Runtime: mpv (libmpv).

## Credits

Forked from [neri-play](https://github.com/HamzaAkramv15/neri-play) by Hamza Akram, itself built on
[yami-play](https://github.com/Trendorin/yami-play) by Trendorin. MIT, see [LICENSE](LICENSE).
