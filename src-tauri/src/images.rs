//! PNG e miniatura das imagens copiadas.

use image::{ImageFormat, RgbaImage, imageops};
use std::path::Path;

/// Lado maior da miniatura (cobre o glifo de 40 px em tela 200%).
pub const THUMB_MAX: u32 = 160;

/// Grava o PNG e a miniatura. Devolve o tamanho do PNG em bytes.
pub fn save(
    png: &Path,
    thumb: &Path,
    width: u32,
    height: u32,
    rgba: Vec<u8>,
) -> Result<u64, String> {
    let img = RgbaImage::from_raw(width, height, rgba).ok_or("imagem com tamanho inconsistente")?;
    for p in [png, thumb] {
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
    }
    img.save_with_format(png, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let (tw, th) = thumb_size(width, height);
    imageops::thumbnail(&img, tw, th)
        .save_with_format(thumb, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    std::fs::metadata(png)
        .map(|m| m.len())
        .map_err(|e| e.to_string())
}

pub fn thumb_size(w: u32, h: u32) -> (u32, u32) {
    let (w, h) = (w.max(1), h.max(1));
    if w <= THUMB_MAX && h <= THUMB_MAX {
        return (w, h);
    }
    let scale =
        |a: u32, b: u32| ((u64::from(a) * u64::from(THUMB_MAX)) / u64::from(b)).max(1) as u32;
    if w >= h {
        (THUMB_MAX, scale(h, w))
    } else {
        (scale(w, h), THUMB_MAX)
    }
}

pub fn load_rgba(png: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let img = image::open(png).map_err(|e| e.to_string())?.to_rgba8();
    Ok((img.width(), img.height(), img.into_raw()))
}

/// Alguns programas mandam bitmap de 32 bits com o alfa todo zerado; sem isto a imagem fica invisível.
pub fn fix_alpha(rgba: &mut [u8]) {
    if rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
        for p in rgba.as_chunks_mut::<4>().0 {
            p[3] = 255;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miniatura_mantem_proporcao() {
        assert_eq!(thumb_size(2560, 1440), (160, 90));
        assert_eq!(thumb_size(100, 50), (100, 50));
        assert_eq!(thumb_size(90, 1800), (8, 160));
        assert_eq!(thumb_size(0, 0), (1, 1));
    }

    #[test]
    fn grava_e_le_os_mesmos_pixels() {
        let dir = tempfile::tempdir().unwrap();
        let (png, thumb) = (dir.path().join("a.png"), dir.path().join("t").join("a.png"));
        let rgba: Vec<u8> = (0..24).collect(); // 3 × 2 pixels
        let bytes = save(&png, &thumb, 3, 2, rgba.clone()).unwrap();
        assert!(bytes > 0 && thumb.exists());
        assert_eq!(load_rgba(&png).unwrap(), (3, 2, rgba));
    }

    #[test]
    fn alfa_todo_zerado_vira_opaco_e_misto_nao_muda() {
        let mut zero = vec![10, 20, 30, 0, 40, 50, 60, 0];
        fix_alpha(&mut zero);
        assert_eq!(zero, [10, 20, 30, 255, 40, 50, 60, 255]);
        let mut mixed = vec![1, 2, 3, 0, 4, 5, 6, 128];
        fix_alpha(&mut mixed);
        assert_eq!(mixed, [1, 2, 3, 0, 4, 5, 6, 128]);
    }
}
