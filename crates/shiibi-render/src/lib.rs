//! Grilles de sprites : décodage PNG, découpe en cellules, alpha prémultiplié,
//! masque de clic précis au pixel, bords vides retirés pour économiser la mémoire.
//!
//! Tout est préparé au chargement : afficher une image ensuite n'est qu'une copie mémoire.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// Une image de la grille, prête à afficher. Les bords vides de la cellule sont
/// retirés au chargement (moins de mémoire) : l'image occupe le rectangle
/// (`ox`, `oy`, `w`, `h`) dans une cellule de `cell_w` × `cell_h` pixels.
#[derive(Clone, Debug)]
pub struct Frame {
    pub w: u32,
    pub h: u32,
    pub ox: u32,
    pub oy: u32,
    pub cell_w: u32,
    pub cell_h: u32,
    /// RGBA 8 bits, alpha prémultiplié, lignes de haut en bas.
    pub rgba: Vec<u8>,
    /// 1 bit par pixel : vrai si le pixel attrape la souris.
    mask: Vec<u64>,
}

impl Frame {
    fn from_cell(w: u32, h: u32, rgba: Vec<u8>, alpha_threshold: u8) -> Option<Self> {
        // rectangle des pixels non transparents
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        for y in 0..h {
            for x in 0..w {
                if rgba[((y * w + x) * 4 + 3) as usize] > 0 {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x + 1);
                    y1 = y1.max(y + 1);
                }
            }
        }
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        let (cw, ch) = (x1 - x0, y1 - y0);
        let mut out = Vec::with_capacity((cw * ch * 4) as usize);
        for y in y0..y1 {
            let a = ((y * w + x0) * 4) as usize;
            out.extend_from_slice(&rgba[a..a + (cw * 4) as usize]);
        }
        let mut f = Self::prepare(cw, ch, out, alpha_threshold);
        (f.ox, f.oy, f.cell_w, f.cell_h) = (x0, y0, w, h);
        Some(f)
    }

    /// Prémultiplie l'alpha et calcule le masque de clic, sans rogner.
    fn prepare(w: u32, h: u32, mut rgba: Vec<u8>, alpha_threshold: u8) -> Self {
        let mut mask = vec![0u64; ((w * h) as usize).div_ceil(64)];
        for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
            let a = px[3] as u16;
            for c in &mut px[..3] {
                *c = ((*c as u16 * a + 127) / 255) as u8;
            }
            if px[3] >= alpha_threshold.max(1) {
                mask[i / 64] |= 1 << (i % 64);
            }
        }
        Self { w, h, ox: 0, oy: 0, cell_w: w, cell_h: h, rgba, mask }
    }

    /// La même image à la taille de sa cellule (bords vides remis), pour les compositions hors affichage.
    pub fn full(&self) -> Frame {
        let mut f = Frame {
            w: self.cell_w,
            h: self.cell_h,
            ox: 0,
            oy: 0,
            cell_w: self.cell_w,
            cell_h: self.cell_h,
            rgba: vec![0; (self.cell_w * self.cell_h * 4) as usize],
            mask: vec![0; ((self.cell_w * self.cell_h) as usize).div_ceil(64)],
        };
        f.over(self, 0, 0);
        f
    }

    /// Image construite à partir de pixels RGBA droits (non prémultipliés).
    pub fn from_rgba(w: u32, h: u32, rgba: Vec<u8>) -> Self {
        assert_eq!(rgba.len(), (w * h * 4) as usize);
        Self::prepare(w, h, rgba, 1)
    }

    /// Image d'une seule couleur (RGBA droit).
    pub fn solid(w: u32, h: u32, rgba: [u8; 4]) -> Self {
        Self::from_rgba(w, h, rgba.repeat((w * h) as usize))
    }

    /// Le pixel (x, y) de la cellule affichée est-il cliquable ?
    pub fn hit(&self, x: i64, y: i64, mirrored: bool) -> bool {
        let x = if mirrored { self.cell_w as i64 - 1 - x } else { x } - self.ox as i64;
        let y = y - self.oy as i64;
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return false;
        }
        let i = (y * self.w as i64 + x) as usize;
        self.mask[i / 64] & (1 << (i % 64)) != 0
    }

    /// Pose la cellule `src` par-dessus la cellule de cette image, coin haut-gauche en
    /// (`ox`, `oy`) pixels (alpha prémultiplié, « source over »). Sert aux icônes et aux
    /// aperçus, pas à l'affichage. Ce qui sort du rectangle de cette image est perdu
    /// (utiliser `full()` d'abord).
    pub fn over(&mut self, src: &Frame, ox: i64, oy: i64) {
        let ox = ox + src.ox as i64 - self.ox as i64;
        let oy = oy + src.oy as i64 - self.oy as i64;
        for sy in 0..src.h as i64 {
            let dy = oy + sy;
            if dy < 0 || dy >= self.h as i64 {
                continue;
            }
            for sx in 0..src.w as i64 {
                let dx = ox + sx;
                if dx < 0 || dx >= self.w as i64 {
                    continue;
                }
                let si = ((sy * src.w as i64 + sx) * 4) as usize;
                let di = ((dy * self.w as i64 + dx) * 4) as usize;
                let inv = 255 - src.rgba[si + 3] as u32;
                for c in 0..4 {
                    let d = self.rgba[di + c] as u32;
                    self.rgba[di + c] = (src.rgba[si + c] as u32 + (d * inv + 127) / 255).min(255) as u8;
                }
            }
        }
    }
}

/// Une grille de sprites découpée.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub cell_w: u32,
    pub cell_h: u32,
    /// Nombre de cellules par ligne.
    pub cols: u32,
    frames: Vec<Option<Frame>>,
}

impl Sheet {
    pub fn load(path: &Path, cell_w: u32, cell_h: u32, alpha_threshold: u8) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("{} : {e}", path.display()))?;
        let mut dec = png::Decoder::new(BufReader::new(file));
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = dec.read_info().map_err(|e| format!("{} : {e}", path.display()))?;
        let size = reader
            .output_buffer_size()
            .ok_or_else(|| format!("{} : image trop grande", path.display()))?;
        let mut buf = vec![0u8; size];
        let info = reader.next_frame(&mut buf).map_err(|e| format!("{} : {e}", path.display()))?;
        buf.truncate(info.buffer_size());
        let rgba = to_rgba(&buf, info.color_type)
            .ok_or_else(|| format!("{} : format de couleur non géré", path.display()))?;
        Self::from_rgba(info.width, info.height, &rgba, cell_w, cell_h, alpha_threshold)
    }

    pub fn from_rgba(
        w: u32,
        h: u32,
        rgba: &[u8],
        cell_w: u32,
        cell_h: u32,
        alpha_threshold: u8,
    ) -> Result<Self, String> {
        if cell_w == 0 || cell_h == 0 || !w.is_multiple_of(cell_w) || !h.is_multiple_of(cell_h) {
            return Err(format!("image {w}x{h} non divisible en cellules {cell_w}x{cell_h}"));
        }
        let (cols, rows) = (w / cell_w, h / cell_h);
        let mut frames = Vec::with_capacity((cols * rows) as usize);
        for r in 0..rows {
            for c in 0..cols {
                let mut cell = Vec::with_capacity((cell_w * cell_h * 4) as usize);
                for y in 0..cell_h {
                    let start = (((r * cell_h + y) * w + c * cell_w) * 4) as usize;
                    cell.extend_from_slice(&rgba[start..start + (cell_w * 4) as usize]);
                }
                frames.push(Frame::from_cell(cell_w, cell_h, cell, alpha_threshold));
            }
        }
        Ok(Self { cell_w, cell_h, cols, frames })
    }

    /// Image d'index `i` (gauche à droite, haut en bas), `None` si la cellule est vide.
    pub fn frame(&self, i: u16) -> Option<&Frame> {
        self.frames.get(i as usize).and_then(|f| f.as_ref())
    }

    /// Mémoire occupée par les pixels, en octets.
    pub fn bytes(&self) -> usize {
        self.frames.iter().flatten().map(|f| f.rgba.len() + f.mask.len() * 8).sum()
    }
}

fn to_rgba(buf: &[u8], ct: png::ColorType) -> Option<Vec<u8>> {
    use png::ColorType::*;
    Some(match ct {
        Rgba => buf.to_vec(),
        Rgb => buf.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        GrayscaleAlpha => buf.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        Indexed => return None, // impossible après normalize_to_color8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet() -> Sheet {
        // 2 cellules 2x1 : [rouge opaque, transparent] [vide, vide]
        let px = [255, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        Sheet::from_rgba(4, 1, &px, 2, 1, 32).unwrap()
    }

    #[test]
    fn cellule_vide_ignoree() {
        let s = sheet();
        assert!(s.frame(0).is_some());
        assert!(s.frame(1).is_none());
    }

    #[test]
    fn masque_et_miroir() {
        let s = sheet();
        let f = s.frame(0).unwrap();
        assert!(f.hit(0, 0, false));
        assert!(!f.hit(1, 0, false));
        assert!(f.hit(1, 0, true));
        assert!(!f.hit(5, 0, false));
        // bords vides retirés au chargement, remis par full()
        assert_eq!((f.w, f.ox, f.cell_w), (1, 0, 2));
        assert_eq!(f.full().rgba, vec![255, 0, 0, 255, 0, 0, 0, 0]);
    }

    #[test]
    fn superposition() {
        let mut dst = Sheet::from_rgba(1, 1, &[0, 0, 255, 255], 1, 1, 32).unwrap().frame(0).unwrap().clone();
        let src = Sheet::from_rgba(1, 1, &[255, 0, 0, 128], 1, 1, 32).unwrap().frame(0).unwrap().clone();
        dst.over(&src, 0, 0);
        assert_eq!(dst.rgba, vec![128, 0, 127, 255]);
    }

    #[test]
    fn premultiplication() {
        let px = [200, 100, 50, 128];
        let s = Sheet::from_rgba(1, 1, &px, 1, 1, 32).unwrap();
        assert_eq!(s.frame(0).unwrap().rgba, vec![100, 50, 25, 128]);
    }

    #[test]
    fn charge_le_skin_par_defaut() {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skins/default/textures/body.png");
        let s = Sheet::load(&p, 256, 256, 32).unwrap();
        for i in [0u16, 1, 2, 8, 15, 16, 17, 18, 20, 24, 27, 32, 38, 40, 41, 48, 49] {
            assert!(s.frame(i).is_some(), "image {i} manquante");
        }
        assert!(s.bytes() < 10 * 1024 * 1024, "{} octets", s.bytes());
    }
}
