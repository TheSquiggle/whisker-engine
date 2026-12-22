//! Pictures: reads SVG and bitmap costumes, turns them into pixels, and answers questions about their shape.
use crate::project::Costume;
use rustc_hash::FxHashMap;
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy)]
pub struct Pose { pub x: f64, pub y: f64, pub dir: f64, pub sx: f64, pub sy: f64, pub fx: [f64; 7] }

pub struct Pixels { pub w: u32, pub h: u32, pub data: Vec<u8> }

pub struct Skin {
    pub costume: Arc<Costume>,
    tree: OnceLock<Option<resvg::usvg::Tree>>,
    shape: OnceLock<Pixels>,
    rows: OnceLock<Vec<(f64, f64, f64)>>,
}

#[derive(Default)]
pub struct Skins { pub list: Vec<Arc<Skin>>, known: FxHashMap<usize, usize> }

type Bounds = (f64, f64, f64, f64);

pub fn fonts() -> Arc<resvg::usvg::fontdb::Database> {
    static DB: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut d = resvg::usvg::fontdb::Database::new();
        for f in [&include_bytes!("../data/NotoSans-Medium.ttf")[..], include_bytes!("../data/SourceSerifPro-Regular.otf"), include_bytes!("../data/handlee-regular.ttf"), include_bytes!("../data/Knewave.ttf"),
                  include_bytes!("../data/Griffy-Regular.ttf"), include_bytes!("../data/Grand9K-Pixel.ttf"), include_bytes!("../data/Scratch.ttf")] { d.load_font_data(f.to_vec()); }
        d.set_sans_serif_family("Noto Sans");
        d.set_serif_family("Source Serif Pro");
        Arc::new(d)
    }).clone()
}

pub fn parse_svg(text: &str) -> Option<resvg::usvg::Tree> {
    let mut t = std::borrow::Cow::Borrowed(text);
    if text.contains("font-family") {
        for (a, b) in [("Sans Serif", "Noto Sans"), ("Handwriting", "Handlee"), ("Marker", "Knewave"), ("Curly", "Griffy"), ("Pixel", "Grand9K Pixel")] { if t.contains(a) { t = t.replace(a, b).into(); } }
        for q in ["\"Serif\"", "'Serif'"] { if t.contains(q) { t = t.replace(q, &q.replace("Serif", "Source Serif Pro")).into(); } }
    }
    let o = resvg::usvg::Options { fontdb: fonts(), font_family: "Noto Sans".into(), ..Default::default() };
    resvg::usvg::Tree::from_str(&t, &o).ok()
}

pub fn draw_tree(tree: &resvg::usvg::Tree, w: u32, h: u32) -> Pixels {
    let (w, h) = (w.max(1), h.max(1));
    let mut p = resvg::tiny_skia::Pixmap::new(w, h).unwrap();
    let s = tree.size();
    let t = resvg::tiny_skia::Transform::from_scale(w as f32 / s.width(), h as f32 / s.height());
    resvg::render(tree, t, &mut p.as_mut());
    Pixels { w, h, data: p.take() }
}

impl Skin {
    pub fn size(&self) -> (f64, f64) { self.costume.size }
    /// The picture with premultiplied alpha. scale = pixels for one Scratch unit. Bitmaps always keep their own size.
    pub fn pixels(&self, scale: f64) -> Pixels {
        let (w, h) = self.size();
        if w <= 0.0 || h <= 0.0 { return Pixels { w: 1, h: 1, data: vec![0; 4] }; }
        if self.costume.svg {
            let tree = self.tree.get_or_init(|| { let b = self.costume.data.read().unwrap_or_default(); parse_svg(&String::from_utf8_lossy(&b)) });
            return match tree { Some(t) => draw_tree(t, (w * scale).ceil() as u32, (h * scale).ceil() as u32), None => Pixels { w: 1, h: 1, data: vec![0; 4] } };
        }
        let Some(i) = self.costume.data.image() else { return Pixels { w: 1, h: 1, data: vec![0; 4] } };
        let (w, h) = i.dimensions();
        let mut data = i.into_raw();
        for p in data.chunks_exact_mut(4) { let a = p[3] as u32; if a < 255 { for c in &mut p[..3] { *c = ((*c as u32 * a + 127) / 255) as u8; } } }
        Pixels { w, h, data }
    }
    fn shape(&self) -> &Pixels {
        self.shape.get_or_init(|| { let (w, h) = self.size(); let k = if w.max(h) < 60.0 { 4.0 } else if w.max(h) < 250.0 { 2.0 } else { 1.0 }; self.pixels(k) })
    }
}

/// The matrix of scratch-render: (a, b, c, d, x, y)
pub fn matrix(size: (f64, f64), center: (f64, f64), p: &Pose) -> [f64; 6] {
    let r = (270.0 - p.dir).to_radians();
    let (c, s) = (r.cos(), r.sin());
    let (w, h) = (size.0 * p.sx / 100.0, size.1 * p.sy / 100.0);
    let (ax, ay) = ((center.0 - size.0 / 2.0) * p.sx / 100.0, -(center.1 - size.1 / 2.0) * p.sy / 100.0);
    [w * c, w * s, -h * s, h * c, c * ax - s * ay + p.x, s * ax + c * ay + p.y]
}

impl Skins {
    pub fn add(&mut self, c: Arc<Costume>) -> usize {
        let k = Arc::as_ptr(&c) as usize;
        if let Some(i) = self.known.get(&k) { return *i; }
        self.list.push(Arc::new(Skin { costume: c, tree: OnceLock::new(), shape: OnceLock::new(), rows: OnceLock::new() }));
        self.known.insert(k, self.list.len() - 1);
        self.list.len() - 1
    }
    pub fn size(&self, s: usize) -> (f64, f64) { self.list[s].costume.size }
    pub fn matrix(&self, s: usize, p: &Pose) -> [f64; 6] { let c = &self.list[s].costume; matrix(c.size, c.center, p) }

    /// left, right, bottom, top of the whole picture
    pub fn bounds(&self, s: usize, p: &Pose) -> Bounds {
        let m = self.matrix(s, p);
        let (x, y) = (0.5 * m[0].abs() + 0.5 * m[2].abs(), 0.5 * m[1].abs() + 0.5 * m[3].abs());
        (m[4] - x, m[4] + x, m[5] - y, m[5] + y)
    }
    /// The same, but only for the pixels you can see
    pub fn tight_bounds(&self, s: usize, p: &Pose) -> Bounds {
        let (w, h) = self.size(s);
        // One line for every row of the picture: its height, then the first and the last pixel you can see
        let rows = |fx: &[f64; 7]| -> Vec<(f64, f64, f64)> {
            let (nx, ny) = (w.ceil() as usize, h.ceil() as usize);
            (0..ny).filter_map(|y| {
                let v = y as f64 / h;
                let seen = |x: &usize| { let (a, b) = bend(*x as f64 / w, v, fx, (w, h)); self.solid(s, a, b) };
                let a = (0..nx).find(seen)?;
                let b = (0..nx).rev().find(seen)?;
                Some((v + 0.5 / h, (a as f64 + 0.5) / w, (b as f64 + 0.5) / w))
            }).collect()
        };
        let bent;
        let rows = if p.fx[1..5].iter().any(|v| *v != 0.0) { bent = rows(&p.fx); &bent } else { self.list[s].rows.get_or_init(|| rows(&[0.0; 7])) };
        if rows.is_empty() { return self.bounds(s, p); }
        let m = self.matrix(s, p);
        let mut b = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for (v, a, c) in rows { for u in [a, c] {
            let (px, py) = (0.5 - u, v - 0.5);
            let (x, y) = (m[0] * px + m[2] * py + m[4], m[1] * px + m[3] * py + m[5]);
            b = (b.0.min(x), b.1.max(x), b.2.min(y), b.3.max(y));
        } }
        b
    }
    fn local(&self, s: usize, p: &Pose, x: f64, y: f64) -> Option<(f64, f64)> {
        let m = self.matrix(s, p);
        let d = m[0] * m[3] - m[1] * m[2];
        if d.abs() < 1e-12 { return None; }
        let (dx, dy) = (x - m[4], y - m[5]);
        let (px, py) = ((dx * m[3] - dy * m[2]) / d, (dy * m[0] - dx * m[1]) / d);
        Some(bend(0.5 - px, py + 0.5, &p.fx, self.size(s)))
    }
    pub fn hit(&self, s: usize, p: &Pose, x: f64, y: f64) -> bool {
        let Some((u, v)) = self.local(s, p, x, y) else { return false };
        self.solid(s, u, v)
    }
    /// Is there something to see at this place of the picture? 0 to 1 from left to right and from top to bottom
    fn solid(&self, s: usize, u: f64, v: f64) -> bool {
        let q = self.list[s].shape();
        let (i, j) = ((u * (q.w as f64 - 1.0)).floor() as i64, (v * (q.h as f64 - 1.0)).floor() as i64);
        let at = |i: i64, j: i64| i >= 0 && j >= 0 && i < q.w as i64 && j < q.h as i64 && q.data[((j * q.w as i64 + i) * 4 + 3) as usize] > 0;
        at(i, j) || at(i + 1, j) || at(i, j + 1) || at(i + 1, j + 1)
    }
    /// The color at a point of the stage, premultiplied, 0 to 255
    pub fn sample(&self, s: usize, p: &Pose, x: f64, y: f64, ghost: bool) -> [f32; 4] {
        let Some((u, v)) = self.local(s, p, x, y) else { return [0.0; 4] };
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) { return [0.0; 4]; }
        let q = self.list[s].shape();
        let (i, j) = ((u * (q.w as f64 - 1.0)).floor() as usize, (v * (q.h as f64 - 1.0)).floor() as usize);
        let k = (j * q.w as usize + i) * 4;
        let mut c = [q.data[k] as f32, q.data[k + 1] as f32, q.data[k + 2] as f32, q.data[k + 3] as f32];
        if c[3] == 0.0 { return c; }
        if p.fx[0] != 0.0 || p.fx[5] != 0.0 {
            let a = c[3] / 255.0;
            let mut r = [c[0] / a / 255.0, c[1] / a / 255.0, c[2] / a / 255.0];
            if p.fx[0] != 0.0 {
                let (hi, lo) = (r[0].max(r[1]).max(r[2]), r[0].min(r[1]).min(r[2]));
                let d = hi - lo;
                let mut h = if d == 0.0 { 0.0 } else if hi == r[0] { ((r[1] - r[2]) / d).rem_euclid(6.0) / 6.0 } else if hi == r[1] { ((r[2] - r[0]) / d + 2.0) / 6.0 } else { ((r[0] - r[1]) / d + 4.0) / 6.0 };
                let (mut sa, mut va) = (if hi == 0.0 { 0.0 } else { d / hi }, hi);
                if va < 0.055 { h = 0.0; sa = 1.0; va = 0.055; } else if sa < 0.09 { h = 0.0; sa = 0.09; }
                h = (h + (p.fx[0] as f32 / 200.0)).rem_euclid(1.0);
                let f = |x: f32| x.clamp(0.0, 1.0);
                let e = [f((h * 6.0 - 3.0).abs() - 1.0), f(2.0 - (h * 6.0 - 2.0).abs()), f(2.0 - (h * 6.0 - 4.0).abs())];
                for i in 0..3 { r[i] = e[i] * va * sa + va - va * sa; }
            }
            for i in 0..3 { c[i] = (r[i] + p.fx[5] as f32 / 100.0).clamp(0.0, 1.0) * a * 255.0; }
        }
        if ghost && p.fx[6] != 0.0 { let g = 1.0 - p.fx[6] as f32 / 100.0; for v in &mut c { *v *= g; } }
        c
    }
}

/// What the fisheye, whirl, pixelate and mosaic effects do to a place in the picture
fn bend(mut u: f64, mut v: f64, fx: &[f64; 7], size: (f64, f64)) -> (f64, f64) {
    if fx[1] == 0.0 && fx[2] == 0.0 && fx[3] == 0.0 && fx[4] == 0.0 { return (u, v); }
    if fx[4] != 0.0 { let m = mosaic(fx[4]); u = (m * u).fract(); v = (m * v).fract(); }
    if fx[3] != 0.0 { let (a, b) = (size.0 / (fx[3].abs() / 10.0), size.1 / (fx[3].abs() / 10.0)); u = ((u * a).floor() + 0.5) / a; v = ((v * b).floor() + 0.5) / b; }
    if fx[2] != 0.0 {
        let (x, y) = (u - 0.5, v - 0.5);
        let f = (1.0 - x.hypot(y) / 0.5).max(0.0);
        let (s, c) = (-fx[2].to_radians() * f * f).sin_cos();
        u = c * x + s * y + 0.5; v = -s * x + c * y + 0.5;
    }
    if fx[1] != 0.0 {
        let (x, y) = ((u - 0.5) * 2.0, (v - 0.5) * 2.0);
        let l = x.hypot(y);
        if l > 0.0 { let r = l.min(1.0).powf(fisheye(fx[1])) * l.max(1.0); u = 0.5 + r * x / l * 0.5; v = 0.5 + r * y / l * 0.5; }
    }
    (u, v)
}
pub fn mosaic(v: f64) -> f64 { ((v.abs() + 10.0) / 10.0).round().clamp(1.0, 512.0) }
pub fn fisheye(v: f64) -> f64 { ((v + 100.0) / 100.0).max(0.0) }
