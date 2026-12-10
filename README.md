# xcyOS-apps

The apps of the xcyOS desktop (xcywm + xcyshell): small Wayland programs with their own pixel
renderer, no toolkit, a few megabytes each. They follow the xcyshell look and language
(`~/.config/xcyshell/style.json`) and work on any Wayland compositor.

| app | what it is |
|---|---|
| [xcy-files](files/README.md) | file manager, and the file dialog of every app through `xdg-desktop-portal` |
| [xcy-view](view/README.md) | image viewer and quick editor |
| [xcy-play](play/README.md) | video and music player on libmpv |
| [xcy-shot](shot/README.md) | screenshots, marks, colour picker, OCR and QR |

The login screen lives in its own repository, [xcyOS-login](https://github.com/xcycx/xcyOS-login).

## Build

One Cargo workspace. The shared renderer is `xcyshell-px`, taken from
[xcyshell](https://github.com/xcycx/xcyshell) at a pinned commit.

```sh
cargo build --release          # all four
cargo test --release
```

On xcyOS the package manager installs and updates them (`xbps-install xcy-apps`); they do not
update themselves.

## Credits

xcyOS-apps is a fork of the neri apps by Hamza Akram
([neri-files](https://github.com/HamzaAkramv15/neri-files),
[neri-view](https://github.com/HamzaAkramv15/neri-view),
[neri-play](https://github.com/HamzaAkramv15/neri-play),
[neri-shot](https://github.com/HamzaAkramv15/neri-shot)), which grew from the yami apps by
[Trendorin](https://github.com/Trendorin/yami). Their full history is kept in this repository.
MIT licence, see [LICENSE](LICENSE) and [NOTICE](NOTICE).
