//! Onde abrir o painel e quando um clique na bandeja deve reabri-lo. Puro, em pixels físicos.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub const GAP: i32 = 12;

/// `above = true` (bandeja): o painel nasce acima do ponto, centrado nele.
/// `above = false` (atalho): canto superior esquerdo abaixo e à direita do ponteiro;
/// se não couber, abre para cima e/ou para a esquerda. Nunca sai da área de trabalho.
pub fn place(anchor: (i32, i32), w: i32, h: i32, area: Area, above: bool) -> (i32, i32) {
    let (ax, ay) = anchor;
    let (mut x, mut y) = if above {
        (ax - w / 2, ay - h - GAP)
    } else {
        (ax + GAP, ay + GAP)
    };
    if !above && y + h > area.y + area.h - GAP {
        y = ay - h - GAP;
    }
    if !above && x + w > area.x + area.w - GAP {
        x = ax - w - GAP;
    }
    x = x.min(area.x + area.w - w - GAP).max(area.x + GAP);
    y = y.min(area.y + area.h - h - GAP).max(area.y + GAP);
    (x, y)
}

/// O clique na bandeja chega depois que o painel perdeu o foco e se escondeu.
/// Se ele sumiu há menos de 300 ms, o clique era para fechar, não para abrir de novo.
pub fn reopen_allowed(now_ms: u128, hidden_at_ms: Option<u128>) -> bool {
    hidden_at_ms.is_none_or(|t| now_ms.saturating_sub(t) > 300)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_HD: Area = Area {
        x: 0,
        y: 0,
        w: 1920,
        h: 1040,
    };

    #[test]
    fn bandeja_embaixo_a_direita() {
        assert_eq!(place((1800, 1040), 384, 560, FULL_HD, true), (1524, 468));
    }

    #[test]
    fn atalho_abre_abaixo_e_a_direita_do_ponteiro() {
        assert_eq!(place((100, 100), 384, 560, FULL_HD, false), (112, 112));
    }

    #[test]
    fn atalho_perto_do_canto_vira_para_cima_e_para_a_esquerda() {
        assert_eq!(place((1900, 1000), 384, 560, FULL_HD, false), (1504, 428));
    }

    #[test]
    fn monitor_a_esquerda_com_coordenadas_negativas() {
        let left = Area {
            x: -1920,
            y: 0,
            w: 1920,
            h: 1040,
        };
        assert_eq!(place((-1000, 500), 384, 560, left, false), (-988, 12));
    }

    #[test]
    fn clique_logo_depois_de_esconder_nao_reabre() {
        assert!(reopen_allowed(1000, None));
        assert!(!reopen_allowed(1000, Some(900)));
        assert!(reopen_allowed(1000, Some(600)));
    }
}
