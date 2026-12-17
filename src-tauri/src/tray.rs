//! Ícone e menu da bandeja.

use crate::commands::{apply_paused, with};
use crate::settings::Lang;
use crate::{mainwin, panel};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_opener::OpenerExt;

pub const ID: &str = "meowmory";
const ICON: &[u8] = include_bytes!("../icons/tray.png");
const ICON_PAUSED: &[u8] = include_bytes!("../icons/tray-paused.png");

/// Guardado no estado para o menu refletir uma pausa feita pela interface.
pub struct TrayHandles {
    pub open: MenuItem<Wry>,
    pub pause: CheckMenuItem<Wry>,
    pub folder: MenuItem<Wry>,
    pub quit: MenuItem<Wry>,
}

/// Textos da bandeja: (abrir, pausar, pasta, sair, dica, dica pausado).
pub fn texts(lang: Lang) -> [&'static str; 6] {
    match lang {
        Lang::En => [
            "Open Meowmory",
            "Pause capture",
            "Open clips folder",
            "Quit",
            "Meowmory",
            "Meowmory (paused)",
        ],
        Lang::Pt => [
            "Abrir o Meowmory",
            "Pausar captura",
            "Abrir pasta dos recortes",
            "Sair",
            "Meowmory",
            "Meowmory (pausado)",
        ],
    }
}

fn icon(paused: bool) -> tauri::Result<Image<'static>> {
    Image::from_bytes(if paused { ICON_PAUSED } else { ICON })
}

fn tooltip(lang: Lang, paused: bool) -> &'static str {
    texts(lang)[if paused { 5 } else { 4 }]
}

pub fn create(app: &AppHandle, paused: bool, lang: Lang) -> tauri::Result<()> {
    let [t_open, t_pause, t_folder, t_quit, ..] = texts(lang);
    let open = MenuItem::with_id(app, "open", t_open, true, None::<&str>)?;
    let pause = CheckMenuItem::with_id(app, "pause", t_pause, true, paused, None::<&str>)?;
    let folder = MenuItem::with_id(app, "folder", t_folder, true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", t_quit, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &pause, &folder, &separator, &quit])?;
    TrayIconBuilder::with_id(ID)
        .icon(icon(paused)?)
        .tooltip(tooltip(lang, paused))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => mainwin::open(app),
            "pause" => {
                let paused = !with(app, |s| s.settings.paused);
                apply_paused(app, paused);
            }
            "folder" => {
                let dir = with(app, |s| s.paths.archive.clone());
                let _ = app.opener().open_path(dir.to_string_lossy(), None::<&str>);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } => panel::toggle_from_tray(tray.app_handle(), rect),
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => mainwin::open(tray.app_handle()),
            _ => {}
        })
        .build(app)?;
    app.manage(TrayHandles {
        open,
        pause,
        folder,
        quit,
    });
    Ok(())
}

/// Ícone, dica e marca do menu seguem o estado de pausa.
pub fn sync_paused(app: &AppHandle, paused: bool) {
    let lang = with(app, |s| s.settings.language);
    if let Some(tray) = app.tray_by_id(ID) {
        if let Ok(img) = icon(paused) {
            let _ = tray.set_icon(Some(img));
        }
        let _ = tray.set_tooltip(Some(tooltip(lang, paused)));
    }
    if let Some(handles) = app.try_state::<TrayHandles>() {
        let _ = handles.pause.set_checked(paused);
    }
}

/// Troca o idioma do menu e da dica.
pub fn sync_lang(app: &AppHandle, lang: Lang) {
    let [t_open, t_pause, t_folder, t_quit, ..] = texts(lang);
    if let Some(h) = app.try_state::<TrayHandles>() {
        let _ = h.open.set_text(t_open);
        let _ = h.pause.set_text(t_pause);
        let _ = h.folder.set_text(t_folder);
        let _ = h.quit.set_text(t_quit);
    }
    let paused = with(app, |s| s.settings.paused);
    if let Some(tray) = app.tray_by_id(ID) {
        let _ = tray.set_tooltip(Some(tooltip(lang, paused)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_em_ingles_por_padrao_e_em_portugues() {
        assert_eq!(texts(Lang::default())[3], "Quit");
        assert_eq!(texts(Lang::Pt)[1], "Pausar captura");
        assert_eq!(tooltip(Lang::En, true), "Meowmory (paused)");
    }
}
