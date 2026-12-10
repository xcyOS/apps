# xcy-files

File manager for Wayland and the file dialog of every app. Part of [xcyOS-apps](../README.md), the app set of the xcyOS desktop
(xcywm + xcyshell). It works on any Wayland compositor, xcyshell not required.

| neutral look (`plain`) | pixel look (`xcyshell`) |
|---|---|
| ![xcy-files in the neutral look](../assets/files/plain.png) | ![xcy-files in the pixel look](../assets/files/pixel.png) |

## What it does

- Tabs and two panes side by side, a grid with thumbnails or a list, natural name order, undo.
- Copy, move and trash in the background with progress; archives through `bsdtar`.
- Drives, phones (MTP), cameras (PTP), iPhones, encrypted drives and network places (SMB, SFTP,
  FTP, WebDAV, NFS) in the sidebar; «connect to a server» remembers the address, never the password.
- The file dialog of browsers, Telegram and every GTK or Qt app through `xdg-desktop-portal`, and
  «show in folder» (`org.freedesktop.FileManager1`).
- Shortcuts by key position: Ctrl+C works in any keyboard layout.

## Install

On xcyOS it comes with the desktop (`xbps-install xcy-apps`). From source, at the top of this
repository: `cargo build --release -p xcy-files`.

Runtime: bsdtar, gvfs (gio), udisks2, xdg-desktop-portal.

## Credits

Forked from [neri-files](https://github.com/HamzaAkramv15/neri-files) by Hamza Akram, itself built on
[yami-files](https://github.com/Trendorin/yami-files) by Trendorin. MIT, see [LICENSE](LICENSE).
