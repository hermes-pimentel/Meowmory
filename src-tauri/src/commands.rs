//! Comandos chamados pela interface. Todos `async`: rodam fora do thread principal.

use crate::clipboard::{self, EVENT_CHANGED};
use crate::limits::Limits;
use crate::model::Kind;
use crate::settings::Settings;
use crate::store::{self, ClipView, Content, HistoryPage, PrunePreview, Store};
use crate::{classify, hotkey, mainwin, material, panel, tray};
use chrono::Local;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

pub const EVENT_SETTINGS: &str = "meowmory://settings";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipContent {
    text: Option<String>,
    image_path: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    settings: Settings,
    archive_dir: String,
    hotkey_ok: bool,
    version: String,
}

/// Roda `f` com o estado travado. A trava é curta: nunca faça I/O lento dentro de `f`.
pub(crate) fn with<R>(app: &AppHandle, f: impl FnOnce(&mut Store) -> R) -> R {
    let state = app.state::<Mutex<Store>>();
    let mut guard = store::lock(&state);
    f(&mut guard)
}

fn settings_view(app: &AppHandle) -> SettingsView {
    let version = app.package_info().version.to_string();
    with(app, |s| SettingsView {
        settings: s.settings.clone(),
        archive_dir: s.paths.archive.to_string_lossy().into_owned(),
        hotkey_ok: s.hotkey_ok,
        version,
    })
}

#[tauri::command]
pub async fn list_recent(app: AppHandle) -> Result<Vec<ClipView>, String> {
    Ok(with(&app, |s| s.list_recent()))
}

#[tauri::command]
pub async fn list_history(
    app: AppHandle,
    kind: Option<Kind>,
    query: String,
    offset: usize,
    limit: usize,
) -> Result<HistoryPage, String> {
    Ok(with(&app, |s| {
        s.history(kind, &query, offset, limit.min(500))
    }))
}

#[tauri::command]
pub async fn clip_content(app: AppHandle, id: String) -> Result<ClipContent, String> {
    let (_, content, _) = with(&app, |s| s.content(&id))?;
    Ok(match content {
        Content::Text(t) => ClipContent {
            text: Some(t),
            image_path: None,
        },
        Content::Image(p) => ClipContent {
            text: None,
            image_path: Some(p.to_string_lossy().into_owned()),
        },
    })
}

#[tauri::command]
pub async fn copy_clip(app: AppHandle, id: String) -> Result<(), String> {
    let (clip, content, in_recent) = with(&app, |s| s.content(&id))?;
    let seq = clipboard::write(&content)?;
    if in_recent {
        // Recente: sobe para o topo e o monitor ignora esta gravação.
        // Item do arquivo: o monitor captura como cópia nova, que é o que ela é.
        with(&app, |s| {
            s.own_write_seq = seq;
            s.recent.bump(&clip.hash, Local::now().fixed_offset());
            s.save_recent()
        })?;
        let _ = app.emit(EVENT_CHANGED, ());
    }
    Ok(())
}

#[tauri::command]
pub async fn delete_clip(app: AppHandle, id: String) -> Result<(), String> {
    with(&app, |s| s.delete(&id))?;
    let _ = app.emit(EVENT_CHANGED, ());
    Ok(())
}

#[tauri::command]
pub async fn get_settings(app: AppHandle) -> Result<SettingsView, String> {
    Ok(settings_view(&app))
}

#[tauri::command]
pub async fn set_settings(app: AppHandle, settings: Settings) -> Result<SettingsView, String> {
    let mut next = settings;
    next.limits = next.limits.clamped();
    let prev = with(&app, |s| std::mem::replace(&mut s.settings, next.clone()));
    if prev.hotkey != next.hotkey {
        let ok = hotkey::apply(&app, Some(prev.hotkey), next.hotkey);
        with(&app, |s| s.hotkey_ok = ok);
    }
    if prev.autostart != next.autostart && !cfg!(debug_assertions) {
        let auto = app.autolaunch();
        let _ = if next.autostart {
            auto.enable()
        } else {
            auto.disable()
        };
    }
    if prev.paused != next.paused {
        tray::sync_paused(&app, next.paused);
    }
    if prev.language != next.language {
        tray::sync_lang(&app, next.language);
    }
    if prev.theme != next.theme {
        for label in [panel::LABEL, mainwin::LABEL] {
            if let Some(w) = app.get_webview_window(label) {
                let _ = w.set_theme(material::window_theme(next.theme));
            }
        }
    }
    with(&app, |s| {
        if prev.limits != s.settings.limits {
            s.prune(Local::now().fixed_offset());
        }
        s.save_settings()
    })?;
    let view = settings_view(&app);
    let _ = app.emit(EVENT_SETTINGS, view.clone());
    let _ = app.emit(EVENT_CHANGED, ());
    Ok(view)
}

#[tauri::command]
pub async fn preview_prune(app: AppHandle, limits: Limits) -> Result<PrunePreview, String> {
    Ok(with(&app, |s| {
        s.prune_preview(&limits.clamped(), Local::now().fixed_offset())
    }))
}

#[tauri::command]
pub async fn open_archive_dir(app: AppHandle) -> Result<(), String> {
    let dir = with(&app, |s| s.paths.archive.clone());
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn reveal_clip(app: AppHandle, id: String) -> Result<(), String> {
    let path = with(&app, |s| s.archive.get(&id).map(|e| e.md_path.clone()))
        .ok_or("o recorte não está no arquivo")?;
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    let url = url.trim();
    if !classify::is_link(url) {
        return Err("não é um link".into());
    }
    let full = if url.to_ascii_lowercase().starts_with("www.") {
        format!("https://{url}")
    } else {
        url.to_string()
    };
    app.opener()
        .open_url(full, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn hide_panel(app: AppHandle) -> Result<(), String> {
    panel::hide(&app);
    Ok(())
}

#[tauri::command]
pub async fn open_main(app: AppHandle) -> Result<(), String> {
    panel::hide(&app);
    mainwin::open(&app);
    Ok(())
}

/// A página diz o tema efetivo (inclusive "sistema" resolvido); o material da janela acompanha.
#[tauri::command]
pub async fn sync_theme(window: tauri::WebviewWindow, dark: bool) -> Result<(), String> {
    let theme = if dark {
        tauri::Theme::Dark
    } else {
        tauri::Theme::Light
    };
    let _ = window.set_theme(Some(theme));
    material::set_dark(&window, dark);
    // O Windows só troca o tom do Mica/acrílico quando o material é aplicado de novo.
    if material::supported() {
        let effect = if window.label() == panel::LABEL {
            tauri::window::Effect::Acrylic
        } else {
            tauri::window::Effect::Mica
        };
        let _ = window.set_effects(tauri::utils::config::WindowEffectsConfig {
            effects: vec![effect],
            ..Default::default()
        });
    }
    Ok(())
}

#[tauri::command]
pub async fn set_paused(app: AppHandle, paused: bool) -> Result<(), String> {
    apply_paused(&app, paused);
    Ok(())
}

/// Usado pelo comando e pelo menu da bandeja.
pub fn apply_paused(app: &AppHandle, paused: bool) {
    let saved = with(app, |s| {
        s.settings.paused = paused;
        s.save_settings()
    });
    if let Err(e) = saved {
        eprintln!("meowmory: {e}");
    }
    tray::sync_paused(app, paused);
    let _ = app.emit(EVENT_SETTINGS, settings_view(app));
}
