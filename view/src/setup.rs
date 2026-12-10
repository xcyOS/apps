// Что ставит `neri-view install`: файлы, вшитые в бинарь, и вопросы к человеку (neri_px::install).

use neri_px::install::{Asset, Choice, Spec};

pub const SPEC: Spec = Spec {
    name: "neri-view",
    version: env!("CARGO_PKG_VERSION"),
    about: ["просмотр и быстрая правка картинок", "image viewer and quick editor", "visualizador e editor rápido de imagens"], // i18n-ok
    deps: "wayland, libxkbcommon",
    assets: &[Asset { path: "applications/neri-view.desktop", body: include_str!("../config/neri-view.desktop") }],
    choices: &[Choice { ask: ["Открывать картинки в neri-view по умолчанию?", "Open pictures in neri-view by default?", "Abrir imagens no neri-view por padrão?"], assets: &[], default_app: true, note: None }], // i18n-ok
};
