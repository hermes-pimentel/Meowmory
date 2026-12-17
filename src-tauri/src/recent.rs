//! Os 10 últimos recortes, mais novo primeiro. Persistidos em `recent.json` pelo Store.

use crate::model::Clip;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

pub const RECENT_MAX: usize = 10;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Recent {
    pub items: Vec<Clip>,
}

impl Recent {
    /// Se o mesmo conteúdo já está na lista, sobe para o topo com a data nova e devolve `true`.
    pub fn bump(&mut self, hash: &str, now: DateTime<FixedOffset>) -> bool {
        match self.items.iter().position(|c| c.hash == hash) {
            Some(pos) => {
                let mut c = self.items.remove(pos);
                c.captured_at = now;
                self.items.insert(0, c);
                true
            }
            None => false,
        }
    }

    /// Põe no topo. Devolve o que saiu pelo fim — ele vai para o arquivo.
    pub fn push(&mut self, clip: Clip) -> Option<Clip> {
        if self.bump(&clip.hash, clip.captured_at) {
            return None;
        }
        self.items.insert(0, clip);
        if self.items.len() > RECENT_MAX {
            self.items.pop()
        } else {
            None
        }
    }

    pub fn remove(&mut self, id: &str) -> Option<Clip> {
        let pos = self.items.iter().position(|c| c.id == id)?;
        Some(self.items.remove(pos))
    }

    pub fn get(&self, id: &str) -> Option<&Clip> {
        self.items.iter().find(|c| c.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Kind;
    use chrono::TimeDelta;

    fn c(n: u32) -> Clip {
        let base = DateTime::parse_from_rfc3339("2026-12-16T10:00:00-03:00").unwrap();
        Clip {
            id: format!("id{n}"),
            kind: Kind::Text,
            captured_at: base + TimeDelta::seconds(i64::from(n)),
            text: Some(format!("texto {n}")),
            lang: None,
            image: None,
            hash: format!("h{n}"),
        }
    }

    #[test]
    fn guarda_no_maximo_dez_e_devolve_o_que_saiu() {
        let mut r = Recent::default();
        for n in 0..10 {
            assert!(r.push(c(n)).is_none());
        }
        let out = r
            .push(c(10))
            .expect("o 11º empurra o mais antigo para fora");
        assert_eq!(out.id, "id0");
        assert_eq!(r.items.len(), RECENT_MAX);
        assert_eq!(r.items[0].id, "id10");
    }

    #[test]
    fn conteudo_repetido_sobe_sem_duplicar() {
        let mut r = Recent::default();
        for n in 1..=3 {
            let _ = r.push(c(n));
        }
        let mut again = c(9);
        again.hash = "h1".into();
        assert!(r.push(again.clone()).is_none());
        let ids: Vec<&str> = r.items.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, ["id1", "id3", "id2"]);
        assert_eq!(r.items[0].captured_at, again.captured_at);
    }

    #[test]
    fn remove_e_get() {
        let mut r = Recent::default();
        let _ = r.push(c(1));
        let _ = r.push(c(2));
        assert!(r.get("id1").is_some());
        assert_eq!(r.remove("id1").map(|x| x.id), Some("id1".to_string()));
        assert!(r.get("id1").is_none());
        assert!(r.remove("nada").is_none());
    }
}
