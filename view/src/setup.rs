// Что ставит `xcy-view install`: файлы, вшитые в бинарь, и вопросы к человеку (xcyshell_px::install).

use xcyshell_px::install::{Asset, Choice, Spec};

pub const SPEC: Spec = Spec {
    name: "xcy-view",
    version: env!("CARGO_PKG_VERSION"),
    about: ["просмотр и быстрая правка картинок", "image viewer and quick editor", "visualizador e editor rápido de imagens"], // i18n-ok
    deps: "wayland, libxkbcommon",
    assets: &[Asset { path: "applications/xcy-view.desktop", body: include_str!("../config/xcy-view.desktop") }],
    choices: &[Choice { ask: ["Открывать картинки в xcy-view по умолчанию?", "Open pictures in xcy-view by default?", "Abrir imagens no xcy-view por padrão?"], assets: &[], default_app: true, note: None }], // i18n-ok
};
