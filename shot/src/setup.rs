// Что ставит `xcy-shot install`: файлы, вшитые в бинарь, и вопросы к человеку (xcyshell_px::install).

use xcyshell_px::install::Spec;

pub const SPEC: Spec = Spec {
    name: "xcy-shot",
    version: env!("CARGO_PKG_VERSION"),
    about: ["скриншоты: разметка, текст и QR со снимка", "screenshots: markup, text and QR from a shot", "capturas: anotações, texto e QR"], // i18n-ok
    deps: "grim, wl-clipboard; optional: tesseract, zbar, wf-recorder (recording), slurp (area recording), xcy-files or zenity",
    assets: &[],
    choices: &[],
};
