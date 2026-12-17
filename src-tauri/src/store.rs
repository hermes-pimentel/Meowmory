//! Estado do app: recentes + arquivo + ajustes, atrás de um `Mutex` gerenciado pelo Tauri,
//! e as visões que a interface recebe.

use crate::archive::{Archive, Entry, search_key};
use crate::fsx;
use crate::limits::Limits;
use crate::model::{Clip, ImageMeta, Kind, summarize};
use crate::recent::Recent;
use crate::settings::Settings;
use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Paths {
    pub data: PathBuf,
    pub archive: PathBuf,
}

impl Paths {
    pub fn settings_json(&self) -> PathBuf {
        self.data.join("settings.json")
    }
    pub fn recent_json(&self) -> PathBuf {
        self.data.join("recent.json")
    }
    pub fn recent_png(&self, id: &str) -> PathBuf {
        self.data.join("recent").join(format!("{id}.png"))
    }
    pub fn thumb(&self, id: &str) -> PathBuf {
        self.data.join("thumbs").join(format!("{id}.png"))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipView {
    pub id: String,
    pub kind: Kind,
    pub captured_at: String,
    pub preview: String,
    pub lang: Option<String>,
    pub chars: usize,
    pub lines: usize,
    pub image: Option<ImageMeta>,
    pub thumb: Option<String>,
    pub file: Option<String>,
    pub recent: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Counts {
    pub all: usize,
    pub text: usize,
    pub link: usize,
    pub code: usize,
    pub image: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryPage {
    pub items: Vec<ClipView>,
    pub total: usize,
    pub counts: Counts,
    pub loading: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrunePreview {
    pub count: usize,
    pub bytes: u64,
}

/// Conteúdo para copiar de novo ou mostrar no detalhe.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Text(String),
    Image(PathBuf),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Triage {
    Ignore,
    Bumped,
    New,
}

pub struct Store {
    pub paths: Paths,
    pub recent: Recent,
    pub archive: Archive,
    pub settings: Settings,
    pub first_run: bool,
    pub hotkey_ok: bool,
    /// Número de sequência da área de transferência logo depois que o próprio Meowmory gravou nela.
    pub own_write_seq: Option<u32>,
}

/// Trava o estado mesmo se um thread anterior entrou em pânico segurando a trava.
pub fn lock(m: &Mutex<Store>) -> std::sync::MutexGuard<'_, Store> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

impl Store {
    pub fn open(paths: Paths) -> Store {
        let (settings, existed) = Settings::load(&paths.settings_json());
        let recent = fs::read_to_string(paths.recent_json())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let archive = Archive::new(paths.archive.clone());
        let store = Store {
            paths,
            recent,
            archive,
            settings,
            first_run: !existed,
            hotkey_ok: false,
            own_write_seq: None,
        };
        store.clean_dir("recent", &store.known_ids(false));
        store
    }

    /// Decisão rápida, com a trava: ignorar, só subir um recente, ou é novo.
    pub fn triage(&mut self, seq: Option<u32>, hash: &str, now: DateTime<FixedOffset>) -> Triage {
        if self.settings.paused || (seq.is_some() && seq == self.own_write_seq) {
            return Triage::Ignore;
        }
        if self.recent.bump(hash, now) {
            return Triage::Bumped;
        }
        Triage::New
    }

    /// Meowmory novo no topo; o que sai pelo fim vai para o arquivo; depois poda e salva.
    pub fn insert(&mut self, clip: Clip, now: DateTime<FixedOffset>) -> Result<(), String> {
        if let Some(old) = self.recent.push(clip) {
            let src = (old.kind == Kind::Image).then(|| self.paths.recent_png(&old.id));
            if let Err(e) = self.archive.write(&old, src.as_deref()) {
                eprintln!("meowmory: não deu para arquivar {}: {e}", old.id);
            }
        }
        self.prune(now);
        self.save_recent()
    }

    pub fn prune(&mut self, now: DateTime<FixedOffset>) {
        let limits = self.settings.limits;
        for id in self.archive.prune(&limits, now) {
            let _ = fs::remove_file(self.paths.thumb(&id));
        }
    }

    pub fn prune_preview(&self, limits: &Limits, now: DateTime<FixedOffset>) -> PrunePreview {
        let (count, bytes) = self.archive.prune_preview(limits, now);
        PrunePreview { count, bytes }
    }

    pub fn save_recent(&self) -> Result<(), String> {
        let json = serde_json::to_vec(&self.recent).map_err(|e| e.to_string())?;
        fsx::write_atomic(&self.paths.recent_json(), &json).map_err(|e| e.to_string())
    }

    pub fn save_settings(&self) -> Result<(), String> {
        self.settings
            .save(&self.paths.settings_json())
            .map_err(|e| e.to_string())
    }

    pub fn delete(&mut self, id: &str) -> Result<(), String> {
        if let Some(c) = self.recent.remove(id) {
            if c.kind == Kind::Image {
                let _ = fs::remove_file(self.paths.recent_png(id));
            }
            let _ = fs::remove_file(self.paths.thumb(id));
            return self.save_recent();
        }
        if self.archive.delete(id) {
            let _ = fs::remove_file(self.paths.thumb(id));
            return Ok(());
        }
        Err("recorte não encontrado".into())
    }

    /// (recorte, conteúdo, está entre os recentes?)
    pub fn content(&self, id: &str) -> Result<(Clip, Content, bool), String> {
        if let Some(c) = self.recent.get(id) {
            let content = match c.kind {
                Kind::Image => Content::Image(self.paths.recent_png(id)),
                _ => Content::Text(c.text.clone().unwrap_or_default()),
            };
            return Ok((c.clone(), content, true));
        }
        let entry = self.archive.get(id).ok_or("recorte não encontrado")?;
        let clip = self.archive.read(id)?;
        let content = match clip.kind {
            Kind::Image => Content::Image(
                entry
                    .image_path
                    .clone()
                    .ok_or("a imagem não está mais na pasta")?,
            ),
            _ => Content::Text(clip.text.clone().unwrap_or_default()),
        };
        Ok((clip, content, false))
    }

    pub fn view_recent(&self, c: &Clip) -> ClipView {
        let (preview, chars, lines) = summarize(c.text.as_deref().unwrap_or(""));
        ClipView {
            id: c.id.clone(),
            kind: c.kind,
            captured_at: c.captured_at.to_rfc3339(),
            preview,
            lang: c.lang.clone(),
            chars,
            lines,
            image: c.image,
            thumb: (c.kind == Kind::Image).then(|| path_str(&self.paths.thumb(&c.id))),
            file: None,
            recent: true,
        }
    }

    pub fn view_entry(&self, e: &Entry) -> ClipView {
        let thumb = (e.kind == Kind::Image)
            .then(|| self.paths.thumb(&e.id))
            .filter(|p| p.exists())
            .or_else(|| e.image_path.clone());
        ClipView {
            id: e.id.clone(),
            kind: e.kind,
            captured_at: e.captured_at.to_rfc3339(),
            preview: e.preview.clone(),
            lang: e.lang.clone(),
            chars: e.chars,
            lines: e.lines,
            image: e.image,
            thumb: thumb.map(|p| path_str(&p)),
            file: Some(path_str(&e.md_path)),
            recent: false,
        }
    }

    pub fn list_recent(&self) -> Vec<ClipView> {
        self.recent
            .items
            .iter()
            .map(|c| self.view_recent(c))
            .collect()
    }

    /// Recentes + arquivo, mais novo primeiro. A busca filtra antes de contar; a categoria, depois.
    pub fn history(
        &self,
        kind: Option<Kind>,
        query: &str,
        offset: usize,
        limit: usize,
    ) -> HistoryPage {
        enum Src<'a> {
            Recent(&'a Clip),
            Archived(&'a Entry),
        }
        let q = query.trim().to_lowercase();
        let mut hits: Vec<(DateTime<FixedOffset>, Kind, Src<'_>)> = Vec::new();
        for c in &self.recent.items {
            if q.is_empty() || search_key(c).contains(&q) {
                hits.push((c.captured_at, c.kind, Src::Recent(c)));
            }
        }
        for e in self.archive.entries() {
            if q.is_empty() || e.search.contains(&q) {
                hits.push((e.captured_at, e.kind, Src::Archived(e)));
            }
        }
        let mut counts = Counts::default();
        for (_, k, _) in &hits {
            counts.all += 1;
            match k {
                Kind::Text => counts.text += 1,
                Kind::Link => counts.link += 1,
                Kind::Code => counts.code += 1,
                Kind::Image => counts.image += 1,
            }
        }
        hits.retain(|(_, k, _)| kind.is_none_or(|want| *k == want));
        hits.sort_by_key(|h| std::cmp::Reverse(h.0));
        let items = hits
            .iter()
            .skip(offset)
            .take(limit)
            .map(|(_, _, src)| match src {
                Src::Recent(c) => self.view_recent(c),
                Src::Archived(e) => self.view_entry(e),
            })
            .collect();
        HistoryPage {
            items,
            total: hits.len(),
            counts,
            loading: !self.archive.loaded,
        }
    }

    fn known_ids(&self, with_archive: bool) -> HashSet<String> {
        let mut ids: HashSet<String> = self.recent.items.iter().map(|c| c.id.clone()).collect();
        if with_archive {
            ids.extend(self.archive.entries().iter().map(|e| e.id.clone()));
        }
        ids
    }

    /// Miniaturas sem dono (recorte apagado à mão, por exemplo). Só depois da varredura.
    pub fn clean_thumbs(&self) {
        if self.archive.loaded {
            self.clean_dir("thumbs", &self.known_ids(true));
        }
    }

    fn clean_dir(&self, sub: &str, keep: &HashSet<String>) {
        let Ok(files) = fs::read_dir(self.paths.data.join(sub)) else {
            return;
        };
        for f in files.flatten() {
            let p = f.path();
            let id = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            if p.extension().and_then(|e| e.to_str()) == Some("png") && !keep.contains(id) {
                let _ = fs::remove_file(&p);
            }
        }
    }
}

fn path_str(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::classify;
    use crate::model::{hash_text, new_id};
    use chrono::TimeDelta;

    fn base() -> DateTime<FixedOffset> {
        DateTime::parse_from_rfc3339("2026-12-16T10:00:00-03:00").unwrap()
    }

    fn open(dir: &Path) -> Store {
        Store::open(Paths {
            data: dir.join("data"),
            archive: dir.join("Meowmory"),
        })
    }

    fn text_clip(n: i64, text: &str) -> Clip {
        let at = base() + TimeDelta::seconds(n);
        let (kind, lang) = classify(text);
        Clip {
            id: new_id(at),
            kind,
            captured_at: at,
            text: Some(text.into()),
            lang,
            image: None,
            hash: hash_text(text),
        }
    }

    #[test]
    fn o_decimo_primeiro_vai_para_o_arquivo_e_recentes_persistem() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = open(dir.path());
        s.archive.install(Vec::new());
        for n in 0..11 {
            s.insert(text_clip(n, &format!("nota {n}")), base())
                .unwrap();
        }
        assert_eq!(s.recent.items.len(), 10);
        assert_eq!(s.archive.entries().len(), 1);
        assert!(s.archive.entries()[0].md_path.exists());
        let again = open(dir.path());
        assert_eq!(again.recent.items.len(), 10);
        assert_eq!(again.recent.items[0].text.as_deref(), Some("nota 10"));
    }

    #[test]
    fn triagem() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = open(dir.path());
        let c = text_clip(0, "oi");
        s.insert(c.clone(), base()).unwrap();
        assert_eq!(s.triage(Some(5), &c.hash, base()), Triage::Bumped);
        assert_eq!(s.triage(Some(6), "outro", base()), Triage::New);
        s.own_write_seq = Some(7);
        assert_eq!(s.triage(Some(7), "outro", base()), Triage::Ignore);
        s.settings.paused = true;
        assert_eq!(s.triage(Some(8), "outro", base()), Triage::Ignore);
    }

    #[test]
    fn historico_filtra_conta_e_pagina() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = open(dir.path());
        s.archive.install(Vec::new());
        let texts = [
            "https://a.com",
            "https://b.com/x",
            "git status",
            "Comprar café",
            "Ligar para a Ana",
            "https://c.com",
            "cargo build",
            "Reunião às 15h",
            "https://d.com",
            "npm run dev",
            "Café com leite",
            "https://e.com",
        ];
        for (n, t) in texts.iter().enumerate() {
            s.insert(text_clip(n as i64, t), base()).unwrap();
        }
        let all = s.history(None, "", 0, 5);
        assert_eq!((all.items.len(), all.total), (5, 12));
        assert_eq!(
            all.counts,
            Counts {
                all: 12,
                text: 4,
                link: 5,
                code: 3,
                image: 0
            }
        );
        assert_eq!(all.items[0].preview, "https://e.com");
        let links = s.history(Some(Kind::Link), "", 0, 50);
        assert!(links.items.iter().all(|v| v.kind == Kind::Link));
        let cafe = s.history(None, "CAFÉ", 0, 50);
        assert_eq!(cafe.total, 2);
        assert!(!cafe.loading);
    }

    #[test]
    fn conteudo_e_apagar_funcionam_nos_dois_lugares() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = open(dir.path());
        s.archive.install(Vec::new());
        let first = text_clip(0, "primeira\r\nlinha");
        s.insert(first.clone(), base()).unwrap();
        for n in 1..=10 {
            s.insert(text_clip(n, &format!("x{n}")), base()).unwrap();
        }
        let (_, content, recent) = s.content(&first.id).unwrap();
        assert_eq!(content, Content::Text("primeira\r\nlinha".into()));
        assert!(!recent);
        s.delete(&first.id).unwrap();
        assert!(s.content(&first.id).is_err());
        let top = s.recent.items[0].id.clone();
        s.delete(&top).unwrap();
        assert_eq!(s.recent.items.len(), 9);
        assert!(s.delete("nada").is_err());
    }
}
