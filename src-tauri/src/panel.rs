//! O painel rápido: janela sem borda, sempre por cima. Criado quando abre e destruído
//! `IDLE_SECS` depois de fechar: sem janela viva, o WebView2 encerra e o app fica só no núcleo.
//! Reabrir dentro desse intervalo é instantâneo (a janela ainda existe).

use crate::commands::with;
use crate::material::{self, boot_script};
use crate::placement::{Area, place, reopen_allowed};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::utils::config::WindowEffectsConfig;
use tauri::window::Effect;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};

pub const LABEL: &str = "panel";
pub const W: f64 = 384.0;
pub const H: f64 = 560.0;
pub const EVENT_SHOWN: &str = "meowmory://panel-shown";
pub const IDLE_SECS: u64 = 20;

#[derive(Default)]
pub struct PanelState {
    hidden_at: Mutex<Option<u128>>,
    /// Aumenta a cada abertura: um temporizador de destruição antigo não derruba o painel reaberto.
    generation: std::sync::atomic::AtomicU64,
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Cria o painel já posicionado; ele aparece quando a página termina de carregar.
fn create(app: &AppHandle, pos: Option<(i32, i32)>) -> tauri::Result<()> {
    let effects = material::supported();
    let (theme, lang) = with(app, |s| (s.settings.theme, s.settings.language));
    let script = boot_script(
        LABEL,
        if effects { "acrylic" } else { "solid" },
        theme,
        lang,
    );
    let mut builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
        .title("Meowmory")
        .inner_size(W, H)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .focused(true)
        .shadow(true)
        .theme(material::window_theme(theme))
        .initialization_script(script);
    if effects {
        builder = builder.transparent(true).effects(WindowEffectsConfig {
            effects: vec![Effect::Acrylic],
            ..Default::default()
        });
    }
    let shown = app.clone();
    builder = builder.on_page_load(move |win, payload| {
        if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
            let _ = win.show();
            let _ = win.set_focus();
            let _ = shown.emit(EVENT_SHOWN, ());
        }
    });
    let win = builder.build()?;
    if let Some((x, y)) = pos {
        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
    round_corners(&win);
    let handle = app.clone();
    win.on_window_event(move |event| {
        if let WindowEvent::Focused(false) = event {
            hide(&handle);
        }
    });
    Ok(())
}

/// Janela sem borda nem sempre ganha cantos arredondados sozinha; pede ao DWM.
fn round_corners(win: &WebviewWindow) {
    use windows::Win32::Graphics::Dwm::{
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
    };
    let Ok(hwnd) = win.hwnd() else { return };
    let pref = DWMWCP_ROUND;
    // SAFETY: hwnd é da janela recém-criada; o ponteiro aponta para um valor vivo do tamanho informado.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            std::ptr::from_ref(&pref).cast(),
            std::mem::size_of_val(&pref) as u32,
        )
    };
}

fn show_at(app: &AppHandle, anchor: (i32, i32), above: bool) {
    app.state::<PanelState>()
        .generation
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let mut pos = None;
    let monitor = app
        .monitor_from_point(f64::from(anchor.0), f64::from(anchor.1))
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten());
    if let Some(m) = monitor {
        let s = m.scale_factor();
        let wa = m.work_area();
        let area = Area {
            x: wa.position.x,
            y: wa.position.y,
            w: wa.size.width as i32,
            h: wa.size.height as i32,
        };
        let (x, y) = place(
            anchor,
            (W * s).round() as i32,
            (H * s).round() as i32,
            area,
            above,
        );
        pos = Some((x, y));
    }
    let Some(win) = app.get_webview_window(LABEL) else {
        if let Err(e) = create(app, pos) {
            eprintln!("meowmory: não deu para abrir o painel: {e}");
        }
        return;
    };
    if let Some((x, y)) = pos {
        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
    let _ = win.show();
    let _ = win.set_focus();
    let _ = app.emit(EVENT_SHOWN, ());
}

fn is_visible(app: &AppHandle) -> bool {
    app.get_webview_window(LABEL)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false)
}

/// Clique na bandeja: abre acima do ícone, ou fecha se estava aberto.
pub fn toggle_from_tray(app: &AppHandle, rect: Rect) {
    if is_visible(app) {
        hide(app);
        return;
    }
    let hidden_at = *app
        .state::<PanelState>()
        .hidden_at
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    if !reopen_allowed(now_ms(), hidden_at) {
        return;
    }
    let pos = rect.position.to_physical::<i32>(1.0);
    let size = rect.size.to_physical::<i32>(1.0);
    show_at(app, (pos.x + size.width / 2, pos.y), true);
}

/// Atalho global: abre junto ao ponteiro, ou fecha se estava aberto.
pub fn toggle_at_cursor(app: &AppHandle) {
    if is_visible(app) {
        hide(app);
        return;
    }
    let p = app.cursor_position().unwrap_or_default();
    show_at(app, (p.x.round() as i32, p.y.round() as i32), false);
}

pub fn hide(app: &AppHandle) {
    let Some(win) = app.get_webview_window(LABEL) else {
        return;
    };
    if win.is_visible().unwrap_or(false) {
        let _ = win.hide();
        let state = app.state::<PanelState>();
        *state.hidden_at.lock().unwrap_or_else(|p| p.into_inner()) = Some(now_ms());
        let gen_at_hide = state.generation.load(std::sync::atomic::Ordering::SeqCst);
        let handle = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(IDLE_SECS));
            let state = handle.state::<PanelState>();
            if state.generation.load(std::sync::atomic::Ordering::SeqCst) != gen_at_hide {
                return; // reaberto nesse meio-tempo
            }
            if let Some(w) = handle.get_webview_window(LABEL)
                && !w.is_visible().unwrap_or(true)
            {
                let _ = w.destroy();
            }
        });
    }
}
