// Что ставит `xcy-play install`: файлы, вшитые в бинарь, и вопросы к человеку (xcyshell_px::install).

use xcyshell_px::install::{Asset, Choice, Spec};

pub const SPEC: Spec = Spec {
    name: "xcy-play",
    version: env!("CARGO_PKG_VERSION"),
    about: ["плеер видео и музыки на libmpv", "video and music player on libmpv", "player de vídeo e música com libmpv"], // i18n-ok
    deps: "wayland, libxkbcommon, libmpv",
    assets: &[Asset { path: "applications/xcy-play.desktop", body: include_str!("../config/xcy-play.desktop") }],
    choices: &[Choice { ask: ["Открывать видео и музыку в xcy-play по умолчанию?", "Open video and music in xcy-play by default?", "Abrir vídeo e música no xcy-play por padrão?"], assets: &[], default_app: true, note: None }], // i18n-ok
};
