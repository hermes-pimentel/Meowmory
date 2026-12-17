//! Tipos compartilhados: o recorte, o id legível, o hash do conteúdo e o resumo para a lista.

use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Text,
    Link,
    Code,
    Image,
}

impl Kind {
    /// Nome gravado no cabeçalho do `.md`, em português, para quem abre o arquivo.
    pub fn as_pt(self) -> &'static str {
        match self {
            Kind::Text => "texto",
            Kind::Link => "link",
            Kind::Code => "codigo",
            Kind::Image => "imagem",
        }
    }

    pub fn from_pt(s: &str) -> Option<Kind> {
        match s {
            "texto" => Some(Kind::Text),
            "link" => Some(Kind::Link),
            "codigo" => Some(Kind::Code),
            "imagem" => Some(Kind::Image),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageMeta {
    pub width: u32,
    pub height: u32,
    /// Tamanho do PNG em disco.
    pub bytes: u64,
}

/// Um recorte: o necessário para mostrar, copiar de novo e arquivar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clip {
    pub id: String,
    pub kind: Kind,
    pub captured_at: DateTime<FixedOffset>,
    /// Conteúdo exato de texto, link ou código. `None` para imagem.
    pub text: Option<String>,
    /// Linguagem provável, só para código.
    pub lang: Option<String>,
    pub image: Option<ImageMeta>,
    /// blake3 do conteúdo, 16 caracteres hexadecimais.
    pub hash: String,
}

static SEQ: AtomicU32 = AtomicU32::new(0);

/// Id legível e em ordem de tempo, ex.: `20261216-143205123-07`.
pub fn new_id(at: DateTime<FixedOffset>) -> String {
    let seq = SEQ.fetch_add(1, Ordering::Relaxed) % 100;
    format!("{}-{seq:02}", at.format("%Y%m%d-%H%M%S%3f"))
}

pub fn hash_text(text: &str) -> String {
    short(blake3::hash(text.as_bytes()))
}

pub fn hash_image(width: u32, height: u32, rgba: &[u8]) -> String {
    let mut h = blake3::Hasher::new();
    h.update(&width.to_le_bytes());
    h.update(&height.to_le_bytes());
    h.update(rgba);
    short(h.finalize())
}

fn short(h: blake3::Hash) -> String {
    h.to_hex().as_str()[..16].to_string()
}

/// Início do texto (até 300 caracteres, sem linhas vazias no começo), total de caracteres e de linhas.
pub fn summarize(text: &str) -> (String, usize, usize) {
    let preview: String = text.trim_start().chars().take(300).collect();
    (preview, text.chars().count(), text.lines().count().max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> DateTime<FixedOffset> {
        DateTime::parse_from_rfc3339(s).unwrap()
    }

    #[test]
    fn id_e_legivel_e_segue_o_tempo() {
        let a = new_id(at("2026-12-16T14:32:05.123-03:00"));
        let b = new_id(at("2026-12-16T14:32:06.000-03:00"));
        assert!(a.starts_with("20261216-143205123-"), "{a}");
        assert_eq!(a.len(), "20261216-143205123-00".len());
        assert!(a < b);
    }

    #[test]
    fn ids_no_mesmo_milissegundo_sao_diferentes() {
        let t = at("2026-12-16T14:32:05.123-03:00");
        assert_ne!(new_id(t), new_id(t));
    }

    #[test]
    fn hash_tem_16_hex_e_depende_do_conteudo() {
        assert_eq!(hash_text("oi").len(), 16);
        assert_eq!(hash_text("oi"), hash_text("oi"));
        assert_ne!(hash_text("oi"), hash_text("oi "));
        assert_ne!(hash_image(2, 1, &[0; 8]), hash_image(1, 2, &[0; 8]));
    }

    #[test]
    fn resumo_conta_caracteres_e_linhas() {
        let (preview, chars, lines) = summarize("\n\nolá\nmundo\n");
        assert_eq!(preview, "olá\nmundo\n");
        assert_eq!(chars, 12);
        assert_eq!(lines, 4);
        assert_eq!(summarize("").2, 1);
    }

    #[test]
    fn tipo_vai_e_volta_em_portugues() {
        for k in [Kind::Text, Kind::Link, Kind::Code, Kind::Image] {
            assert_eq!(Kind::from_pt(k.as_pt()), Some(k));
        }
        assert_eq!(Kind::from_pt("outro"), None);
    }
}
