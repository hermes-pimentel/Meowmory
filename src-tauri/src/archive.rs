//! A pasta de recortes: um `.md` por recorte, numa pasta por dia.
//! Só toca em arquivos que ela mesma reconhece (`meowmory: 1`).

use crate::fsx;
use crate::limits::{Limits, plan_prune};
use crate::markdown::{self, slugify};
use crate::model::{Clip, ImageMeta, Kind, summarize};
use chrono::{DateTime, FixedOffset};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Entry {
    pub id: String,
    pub kind: Kind,
    pub captured_at: DateTime<FixedOffset>,
    pub md_path: PathBuf,
    pub image_path: Option<PathBuf>,
    pub image: Option<ImageMeta>,
    pub lang: Option<String>,
    /// `.md` + `.png`.
    pub bytes: u64,
    pub preview: String,
    pub chars: usize,
    pub lines: usize,
    /// Minúsculas dos primeiros 4096 caracteres, para a busca.
    pub search: String,
}

pub struct Archive {
    pub root: PathBuf,
    /// Do mais antigo para o mais novo.
    entries: Vec<Entry>,
    /// A varredura inicial terminou. Antes disso a poda não age.
    pub loaded: bool,
}

impl Archive {
    pub fn new(root: PathBuf) -> Self {
        Archive {
            root,
            entries: Vec::new(),
            loaded: false,
        }
    }

    /// Lê a pasta inteira. Roda sem a trava do Store: pode levar alguns segundos.
    pub fn scan(root: &Path) -> Vec<Entry> {
        let mut out = Vec::new();
        let Ok(days) = fs::read_dir(root) else {
            return out;
        };
        for day in days.flatten() {
            let path = day.path();
            if !path.is_dir() || !is_day_dir(&path) {
                continue;
            }
            let Ok(files) = fs::read_dir(&path) else {
                continue;
            };
            for f in files.flatten() {
                let p = f.path();
                if p.extension().and_then(|e| e.to_str()) == Some("md")
                    && let Some(e) = read_entry(&p)
                {
                    out.push(e);
                }
            }
        }
        out.sort_by_key(|e| e.captured_at);
        out
    }

    /// Junta o que a varredura achou com o que foi gravado enquanto ela rodava.
    pub fn install(&mut self, scanned: Vec<Entry>) {
        let mut all = scanned;
        for e in self.entries.drain(..) {
            if !all.iter().any(|x| x.id == e.id) {
                all.push(e);
            }
        }
        all.sort_by_key(|e| e.captured_at);
        self.entries = all;
        self.loaded = true;
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Grava o recorte. `image_src`: PNG atual na pasta de dados, que é movido para cá.
    pub fn write(&mut self, clip: &Clip, image_src: Option<&Path>) -> Result<PathBuf, String> {
        let day = self
            .root
            .join(clip.captured_at.format("%Y-%m-%d").to_string());
        fs::create_dir_all(&day).map_err(|e| e.to_string())?;
        let base = unique_base(&day, &file_base(clip));
        let md_path = day.join(format!("{base}.md"));
        let (image_path, image_file) = match (clip.kind, image_src) {
            (Kind::Image, Some(src)) => {
                let file = format!("{base}.png");
                let dst = day.join(&file);
                fsx::move_file(src, &dst).map_err(|e| e.to_string())?;
                (Some(dst), Some(file))
            }
            _ => (None, None),
        };
        let md = markdown::render(clip, image_file.as_deref());
        fsx::write_atomic(&md_path, md.as_bytes()).map_err(|e| e.to_string())?;
        let bytes = md.len() as u64 + clip.image.map(|i| i.bytes).unwrap_or(0);
        let entry = entry_from(clip, md_path.clone(), image_path, bytes);
        let pos = self
            .entries
            .partition_point(|e| e.captured_at <= entry.captured_at);
        self.entries.insert(pos, entry);
        Ok(md_path)
    }

    pub fn read(&self, id: &str) -> Result<Clip, String> {
        let e = self.get(id).ok_or("recorte não encontrado")?;
        let src = fs::read_to_string(&e.md_path).map_err(|err| err.to_string())?;
        Ok(markdown::parse(&src)?.clip)
    }

    /// Apaga um recorte do arquivo. `false` se o id não existe.
    pub fn delete(&mut self, id: &str) -> bool {
        let Some(pos) = self.entries.iter().position(|e| e.id == id) else {
            return false;
        };
        remove_files(&self.entries.remove(pos));
        true
    }

    /// Quantos recortes e bytes sairiam com estes limites.
    pub fn prune_preview(&self, limits: &Limits, now: DateTime<FixedOffset>) -> (usize, u64) {
        let cut = plan_prune(&self.pairs(), limits, now);
        (cut, self.entries[..cut].iter().map(|e| e.bytes).sum())
    }

    /// Apaga os mais antigos até caber nos limites. Devolve os ids apagados.
    pub fn prune(&mut self, limits: &Limits, now: DateTime<FixedOffset>) -> Vec<String> {
        if !self.loaded {
            return Vec::new();
        }
        let cut = plan_prune(&self.pairs(), limits, now);
        let removed: Vec<Entry> = self.entries.drain(..cut).collect();
        for e in &removed {
            remove_files(e);
        }
        removed.into_iter().map(|e| e.id).collect()
    }

    fn pairs(&self) -> Vec<(DateTime<FixedOffset>, u64)> {
        self.entries
            .iter()
            .map(|e| (e.captured_at, e.bytes))
            .collect()
    }
}

/// Texto usado pela busca (o mesmo para recentes e arquivados).
pub fn search_key(clip: &Clip) -> String {
    match clip.kind {
        Kind::Image => clip
            .image
            .map(|i| format!("imagem {}x{}", i.width, i.height))
            .unwrap_or_default(),
        _ => clip
            .text
            .as_deref()
            .unwrap_or("")
            .chars()
            .take(4096)
            .collect::<String>()
            .to_lowercase(),
    }
}

/// `HHMMSS-<tipo>-<slug>`
pub fn file_base(clip: &Clip) -> String {
    let time = clip.captured_at.format("%H%M%S");
    let kind = clip.kind.as_pt();
    let text = clip.text.as_deref().unwrap_or("").trim();
    let slug = match clip.kind {
        Kind::Image => clip
            .image
            .map(|i| format!("{}x{}", i.width, i.height))
            .unwrap_or_default(),
        Kind::Link => {
            let bare = text
                .strip_prefix("https://")
                .or_else(|| text.strip_prefix("http://"))
                .unwrap_or(text);
            slugify(bare, 40)
        }
        _ => slugify(text, 40),
    };
    if slug.is_empty() {
        format!("{time}-{kind}")
    } else {
        format!("{time}-{kind}-{slug}")
    }
}

fn unique_base(dir: &Path, base: &str) -> String {
    let free = |b: &str| !dir.join(format!("{b}.md")).exists();
    if free(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base}-{n}"))
        .find(|b| free(b))
        .expect("sempre há um nome livre")
}

fn is_day_dir(p: &Path) -> bool {
    p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
        n.len() == 10
            && n.bytes().enumerate().all(|(i, b)| {
                if i == 4 || i == 7 {
                    b == b'-'
                } else {
                    b.is_ascii_digit()
                }
            })
    })
}

fn read_entry(md: &Path) -> Option<Entry> {
    let src = fs::read_to_string(md).ok()?;
    let parsed = markdown::parse(&src).ok()?;
    let image_path = parsed.image_file.as_ref().map(|f| md.with_file_name(f));
    let image_bytes = image_path
        .as_ref()
        .and_then(|p| fs::metadata(p).ok())
        .map(|m| m.len())
        .unwrap_or(0);
    Some(entry_from(
        &parsed.clip,
        md.to_path_buf(),
        image_path,
        src.len() as u64 + image_bytes,
    ))
}

fn entry_from(clip: &Clip, md_path: PathBuf, image_path: Option<PathBuf>, bytes: u64) -> Entry {
    let (preview, chars, lines) = summarize(clip.text.as_deref().unwrap_or(""));
    Entry {
        id: clip.id.clone(),
        kind: clip.kind,
        captured_at: clip.captured_at,
        md_path,
        image_path,
        image: clip.image,
        lang: clip.lang.clone(),
        bytes,
        preview,
        chars,
        lines,
        search: search_key(clip),
    }
}

fn remove_files(e: &Entry) {
    let _ = fs::remove_file(&e.md_path);
    if let Some(p) = &e.image_path {
        let _ = fs::remove_file(p);
    }
    if let Some(dir) = e.md_path.parent() {
        let _ = fs::remove_dir(dir); // só remove se ficou vazia
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{hash_text, new_id};

    fn clip(at: &str, kind: Kind, text: &str) -> Clip {
        let at = DateTime::parse_from_rfc3339(at).unwrap();
        Clip {
            id: new_id(at),
            kind,
            captured_at: at,
            text: Some(text.into()),
            lang: None,
            image: None,
            hash: hash_text(text),
        }
    }

    fn loaded(dir: &Path) -> Archive {
        let mut a = Archive::new(dir.to_path_buf());
        a.install(Vec::new());
        a
    }

    #[test]
    fn grava_md_com_nome_legivel_na_pasta_do_dia() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = loaded(dir.path());
        let c = clip(
            "2026-12-16T14:32:05.123-03:00",
            Kind::Link,
            "https://github.com/tauri-apps/tauri",
        );
        let md = a.write(&c, None).unwrap();
        assert_eq!(
            md,
            dir.path()
                .join("2026-12-16")
                .join("143205-link-github-com-tauri-apps-tauri.md")
        );
        assert_eq!(
            markdown::parse(&fs::read_to_string(&md).unwrap())
                .unwrap()
                .clip,
            c
        );
        assert_eq!(a.read(&c.id).unwrap(), c);
    }

    #[test]
    fn nome_repetido_ganha_sufixo() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = loaded(dir.path());
        let first = a
            .write(&clip("2026-12-16T14:32:05-03:00", Kind::Text, "oi"), None)
            .unwrap();
        let second = a
            .write(&clip("2026-12-16T14:32:05-03:00", Kind::Text, "oi"), None)
            .unwrap();
        assert!(first.ends_with("143205-texto-oi.md"));
        assert!(second.ends_with("143205-texto-oi-2.md"));
    }

    #[test]
    fn imagem_e_movida_para_o_lado_do_md() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data").join("x.png");
        fs::create_dir_all(src.parent().unwrap()).unwrap();
        fs::write(&src, b"png").unwrap();
        let mut a = loaded(&dir.path().join("Meowmory"));
        let mut c = clip("2026-12-16T14:35:12-03:00", Kind::Image, "");
        c.text = None;
        c.image = Some(ImageMeta {
            width: 2,
            height: 2,
            bytes: 3,
        });
        let md = a.write(&c, Some(&src)).unwrap();
        let png = md.with_file_name("143512-imagem-2x2.png");
        assert!(!src.exists() && png.exists());
        assert_eq!(
            a.get(&c.id).unwrap().image_path.as_deref(),
            Some(png.as_path())
        );
    }

    #[test]
    fn varredura_acha_os_recortes_e_ignora_o_resto() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = loaded(dir.path());
        for (at, t) in [
            ("2026-12-16T10:00:00-03:00", "b"),
            ("2026-12-15T10:00:00-03:00", "a"),
            ("2026-12-16T11:00:00-03:00", "c"),
        ] {
            a.write(&clip(at, Kind::Text, t), None).unwrap();
        }
        fs::write(
            dir.path().join("2026-12-16").join("nota.md"),
            "# minha nota\n",
        )
        .unwrap();
        fs::create_dir_all(dir.path().join("outra")).unwrap();
        fs::write(
            dir.path().join("outra").join("x.md"),
            "---\nmeowmory: 1\n---\n",
        )
        .unwrap();
        let found: Vec<String> = Archive::scan(dir.path())
            .into_iter()
            .map(|e| e.preview)
            .collect();
        assert_eq!(found, ["a", "b", "c"]);
    }

    #[test]
    fn apagar_remove_arquivos_e_pasta_vazia() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = loaded(dir.path());
        let c = clip("2026-12-16T10:00:00-03:00", Kind::Text, "x");
        a.write(&c, None).unwrap();
        assert!(a.delete(&c.id));
        assert!(!dir.path().join("2026-12-16").exists());
        assert!(!a.delete(&c.id));
    }

    #[test]
    fn poda_tira_os_mais_antigos_e_nao_toca_em_arquivo_estranho() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = loaded(dir.path());
        for i in 0..12 {
            a.write(
                &clip(
                    &format!("2026-12-16T10:00:{i:02}-03:00"),
                    Kind::Text,
                    &format!("t{i}"),
                ),
                None,
            )
            .unwrap();
        }
        let stranger = dir.path().join("2026-12-16").join("nota.md");
        fs::write(&stranger, "minha nota").unwrap();
        let limits = Limits {
            max_items: Some(10),
            max_days: None,
            max_mb: None,
        };
        let now = DateTime::parse_from_rfc3339("2026-12-16T12:00:00-03:00").unwrap();
        assert_eq!(a.prune_preview(&limits, now).0, 2);
        assert_eq!(a.prune(&limits, now).len(), 2);
        assert_eq!(a.entries().len(), 10);
        assert_eq!(a.entries()[0].preview, "t2");
        assert!(stranger.exists());
    }

    #[test]
    fn poda_espera_a_varredura_e_install_nao_duplica() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = Archive::new(dir.path().to_path_buf());
        let c = clip("2026-12-16T10:00:00-03:00", Kind::Text, "x");
        a.write(&c, None).unwrap();
        let limits = Limits {
            max_items: Some(10),
            max_days: Some(1),
            max_mb: None,
        };
        let far = DateTime::parse_from_rfc3339("2027-12-16T10:00:00-03:00").unwrap();
        assert!(a.prune(&limits, far).is_empty());
        let scanned = Archive::scan(dir.path());
        a.install(scanned);
        assert_eq!(a.entries().len(), 1);
    }
}
