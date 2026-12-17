//! A área de transferência de verdade: ler, gravar e o thread que escuta mudanças.

use crate::commands::with;
use crate::model::{Clip, ImageMeta, Kind, hash_image, hash_text, new_id};
use crate::store::{Content, Triage};
use crate::{classify, images, privacy};
use chrono::{DateTime, FixedOffset, Local};
use std::borrow::Cow;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub const MAX_TEXT_BYTES: usize = 1_000_000;
pub const MAX_PIXELS: u64 = 40_000_000;
pub const EVENT_CHANGED: &str = "meowmory://changed";

pub enum Incoming {
    Text(String),
    Image {
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    },
}

pub fn spawn_watcher(app: AppHandle) {
    std::thread::Builder::new()
        .name("meowmory-monitor".into())
        .spawn(move || {
            // O Monitor não pode trocar de thread: nasce aqui dentro.
            let mut monitor = match clipboard_win::Monitor::new() {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("meowmory: não deu para escutar a área de transferência: {e}");
                    return;
                }
            };
            loop {
                match monitor.recv() {
                    Ok(true) => {
                        // Programas gravam vários formatos em rajada: espera e junta os avisos.
                        std::thread::sleep(Duration::from_millis(60));
                        while let Ok(true) = monitor.try_recv() {}
                        if let Err(e) = on_change(&app) {
                            eprintln!("meowmory: {e}");
                        }
                    }
                    Ok(false) => break,
                    Err(e) => {
                        eprintln!("meowmory: monitor: {e}");
                        std::thread::sleep(Duration::from_millis(500));
                    }
                }
            }
        })
        .expect("thread do monitor");
}

fn on_change(app: &AppHandle) -> Result<(), String> {
    let (paused, capture_images) = with(app, |s| (s.settings.paused, s.settings.capture_images));
    if paused || privacy::should_skip(&privacy::read_signals()) {
        return Ok(());
    }
    let seq = clipboard_win::raw::seq_num().map(|n| n.get());
    let Some(incoming) = read(capture_images) else {
        return Ok(());
    };
    let now = Local::now().fixed_offset();
    let hash = match &incoming {
        Incoming::Text(t) => hash_text(t),
        Incoming::Image {
            width,
            height,
            rgba,
        } => hash_image(*width, *height, rgba),
    };
    match with(app, |s| s.triage(seq, &hash, now)) {
        Triage::Ignore => return Ok(()),
        Triage::Bumped => with(app, |s| s.save_recent())?,
        Triage::New => {
            let clip = build_clip(app, incoming, hash, now)?;
            with(app, |s| s.insert(clip, now))?;
        }
    }
    let _ = app.emit(EVENT_CHANGED, ());
    Ok(())
}

fn build_clip(
    app: &AppHandle,
    incoming: Incoming,
    hash: String,
    now: DateTime<FixedOffset>,
) -> Result<Clip, String> {
    let id = new_id(now);
    match incoming {
        Incoming::Text(text) => {
            let (kind, lang) = classify::classify(&text);
            Ok(Clip {
                id,
                kind,
                captured_at: now,
                text: Some(text),
                lang,
                image: None,
                hash,
            })
        }
        Incoming::Image {
            width,
            height,
            rgba,
        } => {
            let (png, thumb) = with(app, |s| (s.paths.recent_png(&id), s.paths.thumb(&id)));
            // PNG de tela cheia leva centenas de ms: grava fora da trava.
            let bytes = images::save(&png, &thumb, width, height, rgba)?;
            let image = Some(ImageMeta {
                width,
                height,
                bytes,
            });
            Ok(Clip {
                id,
                kind: Kind::Image,
                captured_at: now,
                text: None,
                lang: None,
                image,
                hash,
            })
        }
    }
}

/// Texto tem prioridade: Excel e Word põem um bitmap junto do texto.
fn read(capture_images: bool) -> Option<Incoming> {
    let mut cb = arboard::Clipboard::new().ok()?;
    for attempt in 0..5 {
        match cb.get_text() {
            Ok(t) if t.trim().is_empty() => break,
            Ok(t) if t.len() > MAX_TEXT_BYTES => return None,
            Ok(t) => return Some(Incoming::Text(t)),
            Err(arboard::Error::ClipboardOccupied) if attempt < 4 => {
                std::thread::sleep(Duration::from_millis(40))
            }
            Err(_) => break,
        }
    }
    if !capture_images {
        return None;
    }
    let img = cb.get_image().ok()?;
    let (width, height) = (
        u32::try_from(img.width).ok()?,
        u32::try_from(img.height).ok()?,
    );
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }
    let mut rgba = img.bytes.into_owned();
    images::fix_alpha(&mut rgba);
    Some(Incoming::Image {
        width,
        height,
        rgba,
    })
}

/// Grava na área de transferência e devolve o número de sequência resultante,
/// que o monitor usa para ignorar a própria gravação.
pub fn write(content: &Content) -> Result<Option<u32>, String> {
    let image = match content {
        Content::Image(p) => Some(images::load_rgba(p)?),
        Content::Text(_) => None,
    };
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    let mut last = String::new();
    for _ in 0..5 {
        let result = match (&image, content) {
            (Some((w, h, rgba)), _) => cb.set_image(arboard::ImageData {
                width: *w as usize,
                height: *h as usize,
                bytes: Cow::Borrowed(rgba.as_slice()),
            }),
            (None, Content::Text(t)) => cb.set_text(t.as_str()),
            (None, Content::Image(_)) => return Err("imagem sem pixels".into()),
        };
        match result {
            Ok(()) => return Ok(clipboard_win::raw::seq_num().map(|n| n.get())),
            Err(e) => {
                last = e.to_string();
                std::thread::sleep(Duration::from_millis(40));
            }
        }
    }
    Err(last)
}
