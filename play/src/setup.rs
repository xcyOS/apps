// Что ставит `neri-play install`: файлы, вшитые в бинарь, и вопросы к человеку (neri_px::install).

use neri_px::install::{Asset, Choice, Spec};

pub const SPEC: Spec = Spec {
    name: "neri-play",
    version: env!("CARGO_PKG_VERSION"),
    about: ["плеер видео и музыки на libmpv", "video and music player on libmpv", "player de vídeo e música com libmpv"], // i18n-ok
    deps: "wayland, libxkbcommon, libmpv",
    assets: &[Asset { path: "applications/neri-play.desktop", body: include_str!("../config/neri-play.desktop") }],
    choices: &[Choice { ask: ["Открывать видео и музыку в neri-play по умолчанию?", "Open video and music in neri-play by default?", "Abrir vídeo e música no neri-play por padrão?"], assets: &[], default_app: true, note: None }], // i18n-ok
};
