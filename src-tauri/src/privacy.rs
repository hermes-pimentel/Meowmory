//! Conteúdo que gerenciadores de senha pedem para ninguém guardar.

use clipboard_win::raw;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Signals {
    /// `ExcludeClipboardContentFromMonitorProcessing` presente.
    pub exclude_monitor: bool,
    /// `Clipboard Viewer Ignore` presente (convenção antiga, ainda usada).
    pub viewer_ignore: bool,
    /// Valor de `CanIncludeInClipboardHistory`, se presente (0 = não guardar).
    pub history_flag: Option<u32>,
}

pub fn should_skip(s: &Signals) -> bool {
    s.exclude_monitor || s.viewer_ignore || s.history_flag == Some(0)
}

/// Lê os sinais do conteúdo atual. Só abre a área de transferência para ler o valor do histórico.
pub fn read_signals() -> Signals {
    let present = |name: &str| {
        raw::register_format(name)
            .map(|f| f.get())
            .filter(|f| raw::is_format_avail(*f))
    };
    let history_flag = present("CanIncludeInClipboardHistory").and_then(|f| {
        let _open = clipboard_win::Clipboard::new_attempts(10).ok()?;
        let mut buf = Vec::new();
        raw::get_vec(f, &mut buf).ok()?;
        let bytes: [u8; 4] = buf.get(..4)?.try_into().ok()?;
        Some(u32::from_le_bytes(bytes))
    });
    Signals {
        exclude_monitor: present("ExcludeClipboardContentFromMonitorProcessing").is_some(),
        viewer_ignore: present("Clipboard Viewer Ignore").is_some(),
        history_flag,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decide_pelos_sinais() {
        assert!(!should_skip(&Signals::default()));
        assert!(should_skip(&Signals {
            exclude_monitor: true,
            ..Default::default()
        }));
        assert!(should_skip(&Signals {
            viewer_ignore: true,
            ..Default::default()
        }));
        assert!(should_skip(&Signals {
            history_flag: Some(0),
            ..Default::default()
        }));
        assert!(!should_skip(&Signals {
            history_flag: Some(1),
            ..Default::default()
        }));
    }
}
