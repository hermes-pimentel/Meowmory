//! Gravação atômica e mover arquivo entre volumes.

use std::{fs, io, path::Path};

/// Grava num `.tmp` ao lado e troca de uma vez: o arquivo nunca fica pela metade.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = path.with_file_name(format!("{name}.tmp"));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

/// `rename` não atravessa volumes (Documentos pode estar em outro disco): aí copia e apaga.
pub fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)?;
    }
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    fs::copy(from, to)?;
    fs::remove_file(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grava_substitui_e_nao_deixa_temporario() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("sub").join("a.json");
        write_atomic(&p, b"um").unwrap();
        write_atomic(&p, b"dois").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"dois");
        assert!(!dir.path().join("sub").join("a.json.tmp").exists());
    }

    #[test]
    fn move_cria_pasta_e_remove_origem() {
        let dir = tempfile::tempdir().unwrap();
        let from = dir.path().join("x.png");
        fs::write(&from, b"png").unwrap();
        let to = dir.path().join("2026-12-16").join("y.png");
        move_file(&from, &to).unwrap();
        assert!(!from.exists());
        assert_eq!(fs::read(&to).unwrap(), b"png");
    }
}
