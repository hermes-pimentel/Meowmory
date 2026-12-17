//! A janela completa: criada ao abrir, destruída ao fechar. O app continua na bandeja.

use crate::commands::with;
use crate::material::{self, boot_script};
use tauri::utils::config::WindowEffectsConfig;
use tauri::window::Effect;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "main";

/// Abre ou traz para a frente. Nunca chame de dentro de um comando síncrono: trava no Windows.
pub fn open(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let effects = material::supported();
    let (theme, lang) = with(app, |s| (s.settings.theme, s.settings.language));
    let mut builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
        .title("Meowmory")
        .inner_size(1040.0, 680.0)
        .min_inner_size(880.0, 540.0)
        .center()
        .theme(material::window_theme(theme))
        .initialization_script(boot_script(
            LABEL,
            if effects { "mica" } else { "solid" },
            theme,
            lang,
        ));
    if effects {
        builder = builder.transparent(true).effects(WindowEffectsConfig {
            effects: vec![Effect::Mica],
            ..Default::default()
        });
    }
    if let Err(e) = builder.build() {
        eprintln!("meowmory: não deu para abrir a janela: {e}");
    }
}
