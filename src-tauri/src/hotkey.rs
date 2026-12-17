//! Atalho global que abre o painel.

use crate::settings::HotkeyPreset;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

pub fn shortcut(p: HotkeyPreset) -> Shortcut {
    let mods = match p {
        HotkeyPreset::WinAltV => Modifiers::SUPER | Modifiers::ALT,
        HotkeyPreset::CtrlAltV => Modifiers::CONTROL | Modifiers::ALT,
        HotkeyPreset::CtrlShiftV => Modifiers::CONTROL | Modifiers::SHIFT,
        HotkeyPreset::AltShiftV => Modifiers::ALT | Modifiers::SHIFT,
    };
    Shortcut::new(Some(mods), Code::KeyV)
}

/// Troca o atalho registrado. `false` se outro programa já usa o novo.
pub fn apply(app: &AppHandle, old: Option<HotkeyPreset>, new: HotkeyPreset) -> bool {
    let gs = app.global_shortcut();
    if let Some(old) = old {
        let _ = gs.unregister(shortcut(old));
    }
    gs.register(shortcut(new)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_opcao_vira_um_atalho_diferente() {
        let all = [
            HotkeyPreset::WinAltV,
            HotkeyPreset::CtrlAltV,
            HotkeyPreset::CtrlShiftV,
            HotkeyPreset::AltShiftV,
        ];
        let ids: std::collections::HashSet<u32> = all.iter().map(|p| shortcut(*p).id()).collect();
        assert_eq!(ids.len(), 4);
        assert_eq!(
            shortcut(HotkeyPreset::WinAltV),
            Shortcut::new(Some(Modifiers::SUPER | Modifiers::ALT), Code::KeyV)
        );
    }
}
