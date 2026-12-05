//! Composition logicielle (Windows, Linux) : les calques sont dessinés dans un tampon
//! BGRA à alpha prémultiplié, à la taille réelle de la fenêtre en pixels, puis le système
//! l'affiche tel quel (fenêtre « layered » sous Windows, visuel 32 bits sous X11).
//! On ne recompose que si une image, une position ou la pose a changé : au repos,
//! rien n'est recalculé.

use super::Pose;
use crate::skin::Placed;
use shiibi_render::Frame;

/// Tampon BGRA prémultiplié, lignes de haut en bas (format natif Windows et X11).
pub struct Canvas {
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
}

/// Transformation du conteneur, en points : x' = cx + a·(x − cx) + tx ; y' = py + d·(y − py).
#[derive(Clone, Copy)]
pub struct Affine {
    pub cx: f64,
    pub a: f64,
    pub tx: f64,
    pub py: f64,
    pub d: f64,
}

impl Affine {
    pub const IDENTITY: Affine = Affine { cx: 0.0, a: 1.0, tx: 0.0, py: 0.0, d: 1.0 };

    /// Même déformation que le conteneur Core Animation de macOS : miroir et échelle
    /// autour du centre horizontal, échelle verticale autour des pieds.
    pub fn from_pose(width: f64, mirrored: bool, pose: Pose) -> Self {
        let m = if mirrored { -1.0 } else { 1.0 };
        Affine { cx: width / 2.0, a: m * pose.sx, tx: m * pose.dx, py: pose.pivot_y, d: pose.sy }
    }
}

impl Canvas {
    pub fn new(w: u32, h: u32) -> Self {
        Self { w, h, bgra: vec![0; (w * h * 4) as usize] }
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if (w, h) != (self.w, self.h) {
            *self = Canvas::new(w, h);
        }
    }

    pub fn clear(&mut self) {
        self.bgra.fill(0);
    }

    /// Dessine `frame` dans le rectangle (x, y, w, h) en points, à travers `t`,
    /// avec `scale` pixels par point. Échantillonnage bilinéaire, « source over ».
    pub fn draw(&mut self, frame: &Frame, x: f64, y: f64, w: f64, h: f64, t: Affine, scale: f64) {
        if frame.w == 0 || frame.h == 0 || t.a == 0.0 || t.d == 0.0 || w <= 0.0 || h <= 0.0 {
            return;
        }
        // boîte englobante à l'écran (en pixels)
        let fx = |px: f64| (t.cx + t.a * (px - t.cx) + t.tx) * scale;
        let fy = |py: f64| (t.py + t.d * (py - t.py)) * scale;
        let (x0, x1) = minmax(fx(x), fx(x + w));
        let (y0, y1) = minmax(fy(y), fy(y + h));
        let xa = x0.floor().max(0.0) as i64;
        let xb = (x1.ceil() as i64).min(self.w as i64);
        let ya = y0.floor().max(0.0) as i64;
        let yb = (y1.ceil() as i64).min(self.h as i64);
        if xa >= xb || ya >= yb {
            return;
        }
        let (sw, sh) = (frame.w as f64, frame.h as f64);
        let kx = sw / w;
        let ky = sh / h;
        let src = &frame.rgba;
        let stride = frame.w as usize * 4;
        for py in ya..yb {
            // centre du pixel -> point du conteneur -> point de l'image -> pixel source
            let cy = (py as f64 + 0.5) / scale;
            let ly = t.py + (cy - t.py) / t.d;
            let v = (ly - y) * ky - 0.5;
            if v < -1.0 || v > sh {
                continue;
            }
            let row = (py as usize * self.w as usize) * 4;
            for px in xa..xb {
                let cx = (px as f64 + 0.5) / scale;
                let lx = t.cx + (cx - t.cx - t.tx) / t.a;
                let u = (lx - x) * kx - 0.5;
                if u < -1.0 || u > sw {
                    continue;
                }
                let s = sample(src, stride, frame.w as i64, frame.h as i64, u, v);
                if s[3] == 0 {
                    continue;
                }
                let di = row + px as usize * 4;
                let d = &mut self.bgra[di..di + 4];
                let ia = 255 - s[3] as u32;
                // source RGBA -> destination BGRA
                d[0] = (s[2] as u32 + (d[0] as u32 * ia + 127) / 255).min(255) as u8;
                d[1] = (s[1] as u32 + (d[1] as u32 * ia + 127) / 255).min(255) as u8;
                d[2] = (s[0] as u32 + (d[2] as u32 * ia + 127) / 255).min(255) as u8;
                d[3] = (s[3] as u32 + (d[3] as u32 * ia + 127) / 255).min(255) as u8;
            }
        }
    }

    /// Rectangles (x, y, largeur, 1) des pixels visibles, ligne par ligne : forme de la
    /// fenêtre pour laisser passer les clics là où il n'y a rien à voir.
    #[cfg_attr(target_os = "windows", allow(dead_code))]
    pub fn opaque_runs(&self, threshold: u8) -> Vec<(i16, i16, u16, u16)> {
        let mut out = Vec::new();
        for y in 0..self.h as usize {
            let row = &self.bgra[y * self.w as usize * 4..(y + 1) * self.w as usize * 4];
            let mut start = None;
            for x in 0..=self.w as usize {
                let on = x < self.w as usize && row[x * 4 + 3] > threshold;
                match (on, start) {
                    (true, None) => start = Some(x),
                    (false, Some(s)) => {
                        out.push((s as i16, y as i16, (x - s) as u16, 1));
                        start = None;
                    }
                    _ => {}
                }
            }
        }
        out
    }
}

fn minmax(a: f64, b: f64) -> (f64, f64) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

/// Lecture bilinéaire (RGBA prémultiplié) ; hors image = transparent.
fn sample(src: &[u8], stride: usize, w: i64, h: i64, u: f64, v: f64) -> [u8; 4] {
    let x0 = u.floor() as i64;
    let y0 = v.floor() as i64;
    let fx = u - x0 as f64;
    let fy = v - y0 as f64;
    let px = |x: i64, y: i64| -> [f64; 4] {
        if x < 0 || y < 0 || x >= w || y >= h {
            return [0.0; 4];
        }
        let i = y as usize * stride + x as usize * 4;
        [src[i] as f64, src[i + 1] as f64, src[i + 2] as f64, src[i + 3] as f64]
    };
    let (a, b, c, d) = (px(x0, y0), px(x0 + 1, y0), px(x0, y0 + 1), px(x0 + 1, y0 + 1));
    let mut out = [0u8; 4];
    for k in 0..4 {
        let top = a[k] + (b[k] - a[k]) * fx;
        let bot = c[k] + (d[k] - c[k]) * fx;
        out[k] = (top + (bot - top) * fy).round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// Clé d'un affichage : si elle ne change pas, on ne recompose pas.
#[derive(Clone, PartialEq)]
pub struct Key(Vec<i32>);

fn quarter(v: f64) -> i32 {
    (v * 4.0).round() as i32
}

/// Corps, visage, émote dans un conteneur déformé par la pose.
pub fn body_key(items: &[Option<Placed>; 3], mirrored: bool, pose: Pose) -> Key {
    let q = |v: f64| (v * 1000.0).round() as i32;
    let mut k = vec![mirrored as i32, q(pose.sx), q(pose.sy), q(pose.dx), q(pose.pivot_y)];
    for p in items {
        match p {
            Some(p) => k.extend([p.key as i32, quarter(p.x), quarter(p.y), quarter(p.w), quarter(p.h)]),
            None => k.push(-1),
        }
    }
    Key(k)
}

pub fn compose_body(c: &mut Canvas, items: &[Option<Placed>; 3], mirrored: bool, pose: Pose, width: f64, scale: f64) {
    c.clear();
    let t = Affine::from_pose(width, mirrored, pose);
    for p in items.iter().flatten() {
        c.draw(p.frame, p.x, p.y, p.w, p.h, t, scale);
    }
}

pub fn scene_key(items: &[(Placed, bool)]) -> Key {
    let mut k = Vec::with_capacity(items.len() * 6);
    for (p, m) in items {
        k.extend([p.key as i32, quarter(p.x), quarter(p.y), quarter(p.w), quarter(p.h), *m as i32]);
    }
    Key(k)
}

pub fn compose_scene(c: &mut Canvas, items: &[(Placed, bool)], scale: f64) {
    c.clear();
    for (p, mirrored) in items {
        // miroir de chaque image autour de son propre centre
        let t = if *mirrored {
            Affine { cx: p.x + p.w / 2.0, a: -1.0, tx: 0.0, py: 0.0, d: 1.0 }
        } else {
            Affine::IDENTITY
        };
        c.draw(p.frame, p.x, p.y, p.w, p.h, t, scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(w: u32, h: u32, rgba: [u8; 4]) -> Frame {
        Frame::solid(w, h, rgba)
    }

    #[test]
    fn dessine_et_inverse_les_canaux() {
        let f = frame(4, 4, [255, 0, 0, 255]);
        let mut c = Canvas::new(8, 8);
        c.draw(&f, 0.0, 0.0, 4.0, 4.0, Affine::IDENTITY, 2.0);
        // rouge opaque -> B=0, G=0, R=255, A=255 au centre
        let i = (4 * 8 + 4) * 4;
        assert_eq!(&c.bgra[i..i + 4], &[0, 0, 255, 255]);
    }

    #[test]
    fn miroir_autour_du_centre() {
        // moitié gauche opaque
        let mut px = Vec::new();
        for _y in 0..2 {
            px.extend([255, 255, 255, 255, 0, 0, 0, 0]);
        }
        let f = Frame::from_rgba(2, 2, px);
        let mut c = Canvas::new(2, 2);
        let pose = Pose { sx: 1.0, sy: 1.0, dx: 0.0, pivot_y: 2.0 };
        c.draw(&f, 0.0, 0.0, 2.0, 2.0, Affine::from_pose(2.0, true, pose), 1.0);
        assert_eq!(c.bgra[3], 0, "gauche transparente après miroir");
        assert_eq!(c.bgra[7], 255, "droite opaque après miroir");
        assert_eq!(c.opaque_runs(0), vec![(1, 0, 1, 1), (1, 1, 1, 1)]);
    }
}
