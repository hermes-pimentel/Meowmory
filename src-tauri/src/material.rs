//! Mica e acrílico de verdade só existem do Windows 11 22H2 (build 22621) em diante.
//! `MEOWMORY_SOLID=1` força o fundo sólido (diagnóstico e capturas de tela comparáveis).

use crate::settings::{Lang, ThemePref};

pub fn supported() -> bool {
    std::env::var_os("MEOWMORY_SOLID").is_none()
        && windows_version::OsVersion::current().build >= 22621
}

pub fn window_theme(pref: ThemePref) -> Option<tauri::Theme> {
    match pref {
        ThemePref::System => None,
        ThemePref::Light => Some(tauri::Theme::Light),
        ThemePref::Dark => Some(tauri::Theme::Dark),
    }
}

/// Mica/acrílico seguem o atributo de modo escuro da janela, não o tema da página.
/// Sem isto, a janela sem borda recebe o material claro sob o texto branco do tema escuro.
pub fn set_dark(win: &tauri::WebviewWindow, dark: bool) {
    use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
    let Ok(hwnd) = win.hwnd() else { return };
    let value: i32 = dark.into(); // BOOL do Win32
    // SAFETY: hwnd é desta janela; o ponteiro aponta para um BOOL vivo do tamanho informado.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            std::ptr::from_ref(&value).cast(),
            std::mem::size_of_val(&value) as u32,
        )
    };
}

/// Roda antes de qualquer script da página: diz à interface qual janela é, o material e o tema.
pub fn boot_script(view: &str, material: &str, theme: ThemePref, lang: Lang) -> String {
    let boot =
        serde_json::json!({ "view": view, "material": material, "theme": theme, "lang": lang });
    format!("window.__MEOWMORY__ = {boot};")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_de_inicio_tem_os_tres_campos() {
        let s = boot_script("panel", "acrylic", ThemePref::Dark, Lang::Pt);
        assert!(
            s.starts_with("window.__MEOWMORY__ = {") && s.ends_with("};"),
            "{s}"
        );
        for part in [
            r#""view":"panel""#,
            r#""material":"acrylic""#,
            r#""theme":"dark""#,
        ] {
            assert!(s.contains(part), "{s}");
        }
    }

    #[test]
    fn tema_do_sistema_nao_forca_a_janela() {
        assert_eq!(window_theme(ThemePref::System), None);
        assert_eq!(window_theme(ThemePref::Dark), Some(tauri::Theme::Dark));
    }
}
