//! O formato do arquivo: um `.md` por recorte, com cabeçalho YAML simples.

use crate::model::{Clip, ImageMeta, Kind};
use chrono::{DateTime, SecondsFormat};

pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, PartialEq)]
pub struct Parsed {
    pub clip: Clip,
    /// Nome do PNG ao lado do `.md` (só imagem).
    pub image_file: Option<String>,
}

/// Crases suficientes para nenhuma sequência do conteúdo fechar o bloco antes da hora.
pub fn fence_for(content: &str) -> String {
    let (mut longest, mut run) = (0usize, 0usize);
    for ch in content.chars() {
        if ch == '`' {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    "`".repeat((longest + 1).max(3))
}

/// Primeira linha não vazia → letras e dígitos em minúsculas, separadas por um `-`, até `max` caracteres.
pub fn slugify(s: &str, max: usize) -> String {
    let line = s
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let mut out = String::new();
    let mut count = 0usize;
    let mut pending_dash = false;
    for ch in line.chars() {
        if count >= max {
            break;
        }
        if ch.is_alphanumeric() {
            if pending_dash && count > 0 {
                out.push('-');
                count += 1;
                if count >= max {
                    break;
                }
            }
            pending_dash = false;
            out.extend(ch.to_lowercase());
            count += 1;
        } else {
            pending_dash = true;
        }
    }
    out
}

fn q(s: &str) -> String {
    serde_json::to_string(s).expect("string sempre vira JSON")
}

pub fn render(clip: &Clip, image_file: Option<&str>) -> String {
    let mut out = String::from("---\n");
    out.push_str(&format!("meowmory: {FORMAT_VERSION}\n"));
    out.push_str(&format!("id: {}\n", q(&clip.id)));
    out.push_str(&format!("tipo: {}\n", clip.kind.as_pt()));
    let at = clip
        .captured_at
        .to_rfc3339_opts(SecondsFormat::Millis, false);
    out.push_str(&format!("capturado: {}\n", q(&at)));
    out.push_str(&format!("hash: {}\n", q(&clip.hash)));
    if let Some(lang) = &clip.lang {
        out.push_str(&format!("linguagem: {}\n", q(lang)));
    }
    if let (Some(img), Some(file)) = (&clip.image, image_file) {
        out.push_str(&format!(
            "imagem: {}\nlargura: {}\naltura: {}\nbytes: {}\n",
            q(file),
            img.width,
            img.height,
            img.bytes
        ));
    }
    out.push_str("---\n");
    let text = clip.text.as_deref().unwrap_or("");
    match clip.kind {
        Kind::Text | Kind::Link => {
            out.push_str(text);
            out.push('\n');
        }
        Kind::Code => {
            let fence = fence_for(text);
            out.push_str(&fence);
            out.push_str(clip.lang.as_deref().unwrap_or(""));
            out.push('\n');
            out.push_str(text);
            out.push('\n');
            out.push_str(&fence);
            out.push('\n');
        }
        Kind::Image => {
            if let (Some(img), Some(file)) = (&clip.image, image_file) {
                out.push_str(&format!(
                    "![Imagem {} × {}]({file})\n",
                    img.width, img.height
                ));
            }
        }
    }
    out
}

pub fn parse(src: &str) -> Result<Parsed, String> {
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let rest = src
        .strip_prefix("---\n")
        .or_else(|| src.strip_prefix("---\r\n"))
        .ok_or("sem cabeçalho")?;
    let mut fields: Vec<(&str, &str)> = Vec::new();
    let mut body_at = None;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        offset += line.len();
        let bare = line.trim_end_matches(['\n', '\r']);
        if bare == "---" {
            body_at = Some(offset);
            break;
        }
        if let Some((k, v)) = bare.split_once(": ") {
            fields.push((k.trim(), v.trim()));
        }
    }
    let body = &rest[body_at.ok_or("cabeçalho sem fim")?..];
    let get = |k: &str| fields.iter().find(|(key, _)| *key == k).map(|(_, v)| *v);
    if get("meowmory") != Some("1") {
        return Err("não é um arquivo do Meowmory".into());
    }
    let id = unquote(get("id").ok_or("sem id")?)?;
    let kind = Kind::from_pt(get("tipo").ok_or("sem tipo")?).ok_or("tipo desconhecido")?;
    let captured = unquote(get("capturado").ok_or("sem data")?)?;
    let captured_at = DateTime::parse_from_rfc3339(&captured).map_err(|e| e.to_string())?;
    let hash = get("hash").map(unquote).transpose()?.unwrap_or_default();
    let lang = get("linguagem").map(unquote).transpose()?;
    let image_file = get("imagem").map(unquote).transpose()?;
    let num = |k: &str| get(k).and_then(|v| v.parse::<u64>().ok());
    let image = match (kind, num("largura"), num("altura")) {
        (Kind::Image, Some(w), Some(h)) => Some(ImageMeta {
            width: w as u32,
            height: h as u32,
            bytes: num("bytes").unwrap_or(0),
        }),
        _ => None,
    };
    let text = match kind {
        Kind::Text | Kind::Link => Some(body.strip_suffix('\n').unwrap_or(body).to_string()),
        Kind::Code => Some(unfence(body)?),
        Kind::Image => None,
    };
    Ok(Parsed {
        clip: Clip {
            id,
            kind,
            captured_at,
            text,
            lang,
            image,
            hash,
        },
        image_file,
    })
}

fn unquote(v: &str) -> Result<String, String> {
    if v.starts_with('"') {
        serde_json::from_str(v).map_err(|e| e.to_string())
    } else {
        Ok(v.to_string())
    }
}

/// Tira a primeira linha (cerca + linguagem) e a cerca final, devolvendo o conteúdo exato.
fn unfence(body: &str) -> Result<String, String> {
    let (first, rest) = body.split_once('\n').ok_or("bloco de código incompleto")?;
    let n = first.chars().take_while(|c| *c == '`').count();
    if n < 3 {
        return Err("bloco de código sem cerca".into());
    }
    let fence = "`".repeat(n);
    let inner = rest.strip_suffix('\n').unwrap_or(rest);
    let inner = inner
        .strip_suffix(fence.as_str())
        .ok_or("cerca final ausente")?;
    Ok(inner.strip_suffix('\n').unwrap_or(inner).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(kind: Kind, text: Option<&str>, lang: Option<&str>) -> Clip {
        Clip {
            id: "20261216-143205123-00".into(),
            kind,
            captured_at: DateTime::parse_from_rfc3339("2026-12-16T14:32:05.123-03:00").unwrap(),
            text: text.map(String::from),
            lang: lang.map(String::from),
            image: None,
            hash: "9f2c1a0b7d4e8f31".into(),
        }
    }

    fn round_trip(c: &Clip) {
        let md = render(c, None);
        let back = parse(&md).expect("deve ler o que escreveu");
        assert_eq!(&back.clip, c, "md:\n{md}");
    }

    #[test]
    fn texto_volta_identico() {
        for s in [
            "olá",
            "linha 1\nlinha 2",
            "termina com quebra\n",
            "crlf\r\nno meio\r\n",
            "---\nfalso: cabeçalho\n---",
            "  espaços  ",
            "a\r",
        ] {
            round_trip(&clip(Kind::Text, Some(s), None));
        }
    }

    #[test]
    fn link_volta_identico() {
        round_trip(&clip(
            Kind::Link,
            Some("https://github.com/tauri-apps/tauri?x=1#y"),
            None,
        ));
    }

    #[test]
    fn codigo_com_crases_volta_identico() {
        for s in [
            "fn main() {}",
            "```\ndentro\n```",
            "termina\n",
            "````quatro````",
        ] {
            round_trip(&clip(Kind::Code, Some(s), Some("rust")));
        }
        round_trip(&clip(Kind::Code, Some("sem linguagem"), None));
    }

    #[test]
    fn cerca_maior_que_qualquer_sequencia_de_crases() {
        assert_eq!(fence_for("sem crase"), "```");
        assert_eq!(fence_for("um ` só"), "```");
        assert_eq!(fence_for("três ``` aqui"), "````");
        assert_eq!(fence_for("cinco `````"), "``````");
    }

    #[test]
    fn imagem_guarda_arquivo_e_medidas() {
        let mut c = clip(Kind::Image, None, None);
        c.image = Some(ImageMeta {
            width: 2560,
            height: 1440,
            bytes: 1_873_402,
        });
        let md = render(&c, Some("143512-imagem-2560x1440.png"));
        assert!(md.contains("![Imagem 2560 × 1440](143512-imagem-2560x1440.png)\n"));
        let back = parse(&md).unwrap();
        assert_eq!(back.clip, c);
        assert_eq!(
            back.image_file.as_deref(),
            Some("143512-imagem-2560x1440.png")
        );
    }

    #[test]
    fn cabecalho_tem_o_formato_documentado() {
        let md = render(&clip(Kind::Link, Some("https://a.com"), None), None);
        assert_eq!(
            md,
            "---\nmeowmory: 1\nid: \"20261216-143205123-00\"\ntipo: link\ncapturado: \"2026-12-16T14:32:05.123-03:00\"\nhash: \"9f2c1a0b7d4e8f31\"\n---\nhttps://a.com\n"
        );
    }

    #[test]
    fn recusa_arquivo_que_nao_e_recorte() {
        assert!(parse("# Minhas notas\n").is_err());
        assert!(parse("---\ntitle: x\n---\ncorpo\n").is_err());
    }

    #[test]
    fn aceita_bom_no_inicio() {
        let md = format!(
            "\u{feff}{}",
            render(&clip(Kind::Text, Some("oi"), None), None)
        );
        assert_eq!(parse(&md).unwrap().clip.text.as_deref(), Some("oi"));
    }

    #[test]
    fn slug_legivel() {
        assert_eq!(slugify("Olá, mundo! Como vai?", 40), "olá-mundo-como-vai");
        assert_eq!(
            slugify("\n\n  github.com/tauri-apps/tauri  ", 40),
            "github-com-tauri-apps-tauri"
        );
        assert_eq!(slugify("***", 40), "");
        assert_eq!(slugify("abcdefghij", 4), "abcd");
        assert_eq!(slugify("ab cd ef", 5), "ab-cd");
    }
}
