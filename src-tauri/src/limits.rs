//! Limites do arquivo e o plano de poda (puro: só decide quantos dos mais antigos saem).

use chrono::{DateTime, FixedOffset, TimeDelta};
use serde::{Deserialize, Serialize};

/// `None` = limite desligado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    pub max_items: Option<u32>,
    pub max_days: Option<u32>,
    pub max_mb: Option<u32>,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_items: Some(5000),
            max_days: Some(90),
            max_mb: Some(1024),
        }
    }
}

impl Limits {
    /// Mantém os números em faixas que fazem sentido.
    pub fn clamped(self) -> Self {
        Limits {
            max_items: self.max_items.map(|v| v.clamp(10, 1_000_000)),
            max_days: self.max_days.map(|v| v.clamp(1, 3650)),
            max_mb: self.max_mb.map(|v| v.clamp(10, 1_000_000)),
        }
    }
}

/// `entries`: (data, bytes) do mais antigo para o mais novo.
/// Devolve quantas das primeiras entradas precisam sair para caber em todos os limites ligados.
pub fn plan_prune(
    entries: &[(DateTime<FixedOffset>, u64)],
    limits: &Limits,
    now: DateTime<FixedOffset>,
) -> usize {
    let n = entries.len();
    let mut cut = 0;
    if let Some(days) = limits.max_days {
        let cutoff = now - TimeDelta::days(i64::from(days));
        cut = cut.max(entries.iter().take_while(|(at, _)| *at < cutoff).count());
    }
    if let Some(max) = limits.max_items {
        cut = cut.max(n.saturating_sub(max as usize));
    }
    if let Some(mb) = limits.max_mb {
        let max_bytes = u64::from(mb) * 1024 * 1024;
        let mut total: u64 = entries[cut..].iter().map(|(_, b)| *b).sum();
        while cut < n && total > max_bytes {
            total -= entries[cut].1;
            cut += 1;
        }
    }
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Limits = Limits {
        max_items: None,
        max_days: None,
        max_mb: None,
    };
    const MB: u64 = 1024 * 1024;

    fn now() -> DateTime<FixedOffset> {
        DateTime::parse_from_rfc3339("2026-12-16T12:00:00-03:00").unwrap()
    }

    /// `n` entradas, uma por dia; a mais antiga tem `n` dias.
    fn daily(n: i64, bytes: u64) -> Vec<(DateTime<FixedOffset>, u64)> {
        (0..n)
            .map(|i| (now() - TimeDelta::days(n - i), bytes))
            .collect()
    }

    #[test]
    fn sem_limites_nada_sai() {
        assert_eq!(plan_prune(&daily(50, 1), &NONE, now()), 0);
    }

    #[test]
    fn limite_de_quantidade() {
        assert_eq!(
            plan_prune(
                &daily(50, 1),
                &Limits {
                    max_items: Some(30),
                    ..NONE
                },
                now()
            ),
            20
        );
    }

    #[test]
    fn limite_de_idade() {
        // idades de 50 a 1 dia; saem as com mais de 30 dias (50..=31 → 20 entradas)
        assert_eq!(
            plan_prune(
                &daily(50, 1),
                &Limits {
                    max_days: Some(30),
                    ..NONE
                },
                now()
            ),
            20
        );
    }

    #[test]
    fn limite_de_tamanho() {
        assert_eq!(
            plan_prune(
                &daily(15, MB),
                &Limits {
                    max_mb: Some(10),
                    ..NONE
                },
                now()
            ),
            5
        );
    }

    #[test]
    fn vale_o_limite_mais_restritivo() {
        let l = Limits {
            max_items: Some(12),
            max_days: Some(14),
            max_mb: Some(5),
        };
        assert_eq!(plan_prune(&daily(15, MB), &l, now()), 10);
    }

    #[test]
    fn clamp_mantem_faixas() {
        let l = Limits {
            max_items: Some(1),
            max_days: Some(0),
            max_mb: Some(5),
        }
        .clamped();
        assert_eq!(
            l,
            Limits {
                max_items: Some(10),
                max_days: Some(1),
                max_mb: Some(10)
            }
        );
    }
}
