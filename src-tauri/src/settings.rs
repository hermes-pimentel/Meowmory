//! Ajustes do usuário em `settings.json`.

use crate::fsx;
use crate::limits::Limits;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HotkeyPreset {
    #[default]
    WinAltV,
    CtrlAltV,
    CtrlShiftV,
    AltShiftV,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePref {
    #[default]
    System,
    Light,
    Dark,
}

/// Idioma da interface. Inglês é o padrão; arquivos antigos sem o campo também ficam em inglês.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Pt,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub hotkey: HotkeyPreset,
    pub limits: Limits,
    pub capture_images: bool,
    pub paused: bool,
    pub theme: ThemePref,
    pub autostart: bool,
    pub language: Lang,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            hotkey: HotkeyPreset::WinAltV,
            limits: Limits::default(),
            capture_images: true,
            paused: false,
            theme: ThemePref::System,
            autostart: true,
            language: Lang::En,
        }
    }
}

impl Settings {
    /// Lê `settings.json` e diz se o arquivo existia (não existir = primeira execução).
    /// Arquivo estragado volta ao padrão sem travar o app.
    pub fn load(path: &Path) -> (Settings, bool) {
        match std::fs::read_to_string(path) {
            Ok(s) => (serde_json::from_str(&s).unwrap_or_default(), true),
            Err(_) => (Settings::default(), false),
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let json = serde_json::to_vec_pretty(self).expect("ajustes sempre viram JSON");
        fsx::write_atomic(path, &json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padrao_quando_nao_existe() {
        let dir = tempfile::tempdir().unwrap();
        let (s, existed) = Settings::load(&dir.path().join("settings.json"));
        assert!(!existed);
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn salva_e_le() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        let s = Settings {
            hotkey: HotkeyPreset::CtrlAltV,
            limits: Limits {
                max_days: None,
                ..Limits::default()
            },
            ..Settings::default()
        };
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p), (s, true));
    }

    #[test]
    fn campo_faltando_vira_padrao_e_arquivo_estragado_tambem() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        std::fs::write(&p, r#"{"paused": true}"#).unwrap();
        let (s, _) = Settings::load(&p);
        assert!(s.paused);
        assert_eq!(s.limits, Limits::default());
        std::fs::write(&p, "{ quebrado").unwrap();
        assert_eq!(Settings::load(&p), (Settings::default(), true));
    }

    #[test]
    fn json_usa_os_nomes_do_contrato() {
        let v = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(v["hotkey"], "win-alt-v");
        assert_eq!(v["theme"], "system");
        assert_eq!(v["captureImages"], true);
        assert_eq!(v["limits"]["maxItems"], 5000);
        assert_eq!(v["language"], "en");
    }
}
