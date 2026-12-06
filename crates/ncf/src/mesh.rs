use std::sync::OnceLock;

use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, Rounding, TextureHandle, Vec2};

use crate::theme::{self, pal, Pal};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeshKind {
    Hero,
    Cover(usize),
    Mark,
    Empty,
}

pub const COVERS: usize = 3;
pub const HERO_GRAIN: f32 = 0.55;
pub const EMPTY_GRAIN: f32 = 0.35;
pub const GRAIN_TILE: usize = 256;
pub const GRAIN_DENSITY: usize = 2;
pub const GRAIN_FREQUENCY: f32 = 0.85;
pub const MARKER_RADIUS: f32 = 7.0;

const SCRIM: [f32; 3] = [9.0 / 255.0, 9.0 / 255.0, 11.0 / 255.0];
const KEEP_FRAMES: u64 = 300;

#[derive(Clone, Copy)]
struct Blob {
    colour: Color32,
    at: (f32, f32),
    size: Option<(f32, f32)>,
    strength: f32,
    stop: f32,
}

struct Ellipse {
    colour: [f32; 3],
    cx: f32,
    cy: f32,
    ix: f32,
    iy: f32,
    strength: f32,
    stop: f32,
}

fn corner(colour: Color32, at: (f32, f32), stop: f32) -> Blob {
    Blob { colour, at, size: None, strength: 1.0, stop }
}

fn layers(kind: MeshKind, p: &Pal) -> (Color32, Vec<Blob>, f32) {
    match kind {
        MeshKind::Hero => (
            p.mesh[0],
            vec![
                corner(p.mesh[4], (0.02, 1.00), 0.50),
                corner(p.mesh[3], (0.62, 0.92), 0.55),
                corner(p.mesh[2], (0.82, 0.18), 0.50),
                corner(p.mesh[1], (0.18, 0.30), 0.52),
            ],
            HERO_GRAIN,
        ),
        MeshKind::Cover(i) => {
            let i = i % COVERS;
            let (a, b) = [((0.20, 0.20), (0.80, 0.80)), ((0.80, 0.10), (0.10, 0.90)), ((0.30, 0.80), (0.90, 0.10))][i];
            (p.cover_base[i], vec![corner(p.cover_b[i], b, 0.60), corner(p.cover_a[i], a, 0.60)], HERO_GRAIN)
        }
        MeshKind::Mark => (p.mark[0], vec![corner(p.mark[2], (0.80, 0.80), 0.60), corner(p.mark[1], (0.20, 0.20), 0.60)], HERO_GRAIN),
        MeshKind::Empty => (
            p.deep,
            vec![
                Blob { colour: p.mesh[1], at: (0.90, 1.00), size: Some((0.40, 0.60)), strength: 0.18, stop: 0.70 },
                Blob { colour: p.mesh[2], at: (0.50, 0.00), size: Some((0.60, 0.80)), strength: 0.22, stop: 0.70 },
            ],
            EMPTY_GRAIN,
        ),
    }
}

fn unit(c: Color32) -> [f32; 3] {
    [c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0]
}

fn over(dst: &mut [f32; 3], src: [f32; 3], a: f32) {
    for k in 0..3 {
        dst[k] += (src[k] - dst[k]) * a;
    }
}

fn scrim_alpha(x: f32) -> f32 {
    if x < 0.55 {
        0.72 + (0.25 - 0.72) * (x / 0.55)
    } else {
        0.25 * (1.0 - (x - 0.55) / 0.45)
    }
}

pub fn mesh_image(kind: MeshKind, size_px: [usize; 2], ppp: f32, p: &Pal) -> ColorImage {
    let [wp, hp] = [size_px[0].max(1), size_px[1].max(1)];
    let ppp = ppp.max(0.25);
    let (w, h) = (wp as f32 / ppp, hp as f32 / ppp);
    let (base, blobs, grain_opacity) = layers(kind, p);
    let base = unit(base);
    let shapes: Vec<Ellipse> = blobs
        .iter()
        .map(|b| {
            let (cx, cy) = (b.at.0 * w, b.at.1 * h);
            let (rx, ry) = match b.size {
                Some((sx, sy)) => (sx * w, sy * h),
                None => (cx.max(w - cx).max(0.001) * std::f32::consts::SQRT_2, cy.max(h - cy).max(0.001) * std::f32::consts::SQRT_2),
            };
            Ellipse { colour: unit(b.colour), cx, cy, ix: 1.0 / rx, iy: 1.0 / ry, strength: b.strength, stop: b.stop }
        })
        .collect();
    let tile = grain();
    let mut pixels = Vec::with_capacity(wp * hp);
    for yp in 0..hp {
        let y = (yp as f32 + 0.5) / ppp;
        for xp in 0..wp {
            let x = (xp as f32 + 0.5) / ppp;
            let mut c = base;
            for e in &shapes {
                let (dx, dy) = ((x - e.cx) * e.ix, (y - e.cy) * e.iy);
                let d2 = dx * dx + dy * dy;
                if d2 < e.stop * e.stop {
                    over(&mut c, e.colour, e.strength * (1.0 - d2.sqrt() / e.stop));
                }
            }
            if kind == MeshKind::Hero {
                over(&mut c, SCRIM, scrim_alpha(x / w));
            }
            let g = grain_at(tile, x, y) * grain_opacity;
            for v in &mut c {
                let lit = if *v <= 0.5 { 2.0 * *v } else { 1.0 };
                *v += (lit - *v) * g;
            }
            let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            pixels.push(Color32::from_rgb(b(c[0]), b(c[1]), b(c[2])));
        }
    }
    ColorImage { size: [wp, hp], pixels }
}

fn grain_at(tile: &[u8], x: f32, y: f32) -> f32 {
    let n = GRAIN_TILE * GRAIN_DENSITY;
    let mask = n - 1;
    let d = GRAIN_DENSITY as f32;
    let (fx, fy) = (x * d - 0.5, y * d - 0.5);
    let (x0, y0) = (fx.floor(), fy.floor());
    let (tx, ty) = (fx - x0, fy - y0);
    let (i0, j0) = (x0 as i64 as usize & mask, y0 as i64 as usize & mask);
    let (i1, j1) = ((i0 + 1) & mask, (j0 + 1) & mask);
    let at = |i: usize, j: usize| tile[j * n + i] as f32;
    let top = at(i0, j0) + (at(i1, j0) - at(i0, j0)) * tx;
    let bottom = at(i0, j1) + (at(i1, j1) - at(i0, j1)) * tx;
    (top + (bottom - top) * ty) / 255.0
}

fn hash(x: u32, y: u32, octave: u32) -> u32 {
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ octave.wrapping_mul(0xcb1a_b31f) ^ 0x6e63_6621;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

const H: f32 = std::f32::consts::FRAC_1_SQRT_2;
const A: f32 = 0.923_88;
const B: f32 = 0.382_683;
const DIRECTIONS: [(f32, f32); 16] = [(1.0, 0.0), (A, B), (H, H), (B, A), (0.0, 1.0), (-B, A), (-H, H), (-A, B), (-1.0, 0.0), (-A, -B), (-H, -H), (-B, -A), (0.0, -1.0), (B, -A), (H, -H), (A, -B)];

fn gradient_noise(x: f32, y: f32, period: u32, octave: u32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let corner = |i: f32, j: f32| {
        let (ci, cj) = ((i as i64).rem_euclid(period as i64) as u32, (j as i64).rem_euclid(period as i64) as u32);
        let (gx, gy) = DIRECTIONS[(hash(ci, cj, octave) & 15) as usize];
        gx * (x - i) + gy * (y - j)
    };
    let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (fade(fx), fade(fy));
    let top = corner(x0, y0) + (corner(x0 + 1.0, y0) - corner(x0, y0)) * u;
    let bottom = corner(x0, y0 + 1.0) + (corner(x0 + 1.0, y0 + 1.0) - corner(x0, y0 + 1.0)) * u;
    top + (bottom - top) * v
}

pub fn grain() -> &'static [u8] {
    static TILE: OnceLock<Vec<u8>> = OnceLock::new();
    TILE.get_or_init(|| {
        let n = GRAIN_TILE * GRAIN_DENSITY;
        let mut out = Vec::with_capacity(n * n);
        for y in 0..n {
            for x in 0..n {
                let mut sum = 0.0;
                let mut amp = 1.0;
                for octave in 0..3u32 {
                    let period = (GRAIN_TILE as f32 * GRAIN_FREQUENCY * (1u32 << octave) as f32).round() as u32;
                    let k = period as f32 / n as f32;
                    sum += gradient_noise(x as f32 * k, y as f32 * k, period, octave) * amp;
                    amp *= 0.5;
                }
                let a = (sum + 1.0) * 0.5;
                out.push(((1.4 * a - 0.35).clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
        out
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Key {
    kind: MeshKind,
    w: u32,
    h: u32,
    dark: bool,
    ppp: u32,
}

#[derive(Clone, Default)]
struct Cache {
    entries: Vec<(Key, TextureHandle, u64)>,
}

fn cache_id() -> egui::Id {
    egui::Id::new("ncf-mesh-cache")
}

fn texture(ctx: &egui::Context, kind: MeshKind, size: Vec2, p: &Pal) -> TextureHandle {
    let kind = match kind {
        MeshKind::Cover(i) => MeshKind::Cover(i % COVERS),
        k => k,
    };
    let round8 = |v: f32| ((v.max(1.0) / 8.0).ceil() * 8.0) as u32;
    let ppp = ctx.pixels_per_point();
    let key = Key { kind, w: round8(size.x), h: round8(size.y), dark: p.dark, ppp: ppp.to_bits() };
    let frame = ctx.cumulative_pass_nr();
    let hit = ctx.data_mut(|d| {
        let c = d.get_temp_mut_or_default::<Cache>(cache_id());
        c.entries.iter_mut().find(|e| e.0 == key).map(|e| {
            e.2 = frame;
            e.1.clone()
        })
    });
    if let Some(t) = hit {
        return t;
    }
    let px = |v: u32| ((v as f32 * ppp).round() as usize).max(1);
    let image = mesh_image(kind, [px(key.w), px(key.h)], ppp, p);
    let tex = ctx.load_texture(format!("ncf-mesh-{kind:?}-{}x{}", key.w, key.h), image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| {
        let c = d.get_temp_mut_or_default::<Cache>(cache_id());
        c.entries.retain(|e| frame.saturating_sub(e.2) <= KEEP_FRAMES);
        c.entries.push((key, tex.clone(), frame));
    });
    tex
}

pub fn textured_shape(rect: Rect, radius: f32, texture: egui::TextureId) -> egui::epaint::RectShape {
    let mut shape = egui::epaint::RectShape::filled(rect, Rounding::same(radius), Color32::WHITE);
    shape.fill_texture_id = texture;
    shape.uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    shape
}

fn textured(painter: &egui::Painter, rect: Rect, radius: f32, tex: &TextureHandle) {
    painter.add(textured_shape(rect, radius, tex.id()));
}

pub fn mesh(painter: &egui::Painter, rect: Rect, radius: f32, kind: MeshKind) {
    let rect = painter.round_rect_to_pixels(rect);
    if rect.width() < 1.0 || rect.height() < 1.0 {
        return;
    }
    let tex = texture(painter.ctx(), kind, rect.size(), &pal());
    textured(painter, rect, radius, &tex);
}

pub fn cover_for(id: &str) -> MeshKind {
    let mut h: u32 = 0x811c_9dc5;
    for b in id.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    MeshKind::Cover(h as usize % COVERS)
}

pub fn bar_colours(p: &Pal) -> [Color32; 4] {
    [p.mesh[3], p.mesh[2], p.mesh[4], p.mesh[1]]
}

fn bar_texture(ctx: &egui::Context, p: &Pal) -> TextureHandle {
    let id = egui::Id::new(("ncf-gradient-bar", p.dark));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let stops = bar_colours(p);
    let n = 256;
    let pixels = (0..n)
        .map(|i| {
            let t = i as f32 / (n - 1) as f32 * (stops.len() - 1) as f32;
            let k = (t.floor() as usize).min(stops.len() - 2);
            theme::mix(stops[k], stops[k + 1], t - k as f32)
        })
        .collect();
    let tex = ctx.load_texture("ncf-gradient-bar", ColorImage { size: [n, 1], pixels }, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

pub fn gradient_bar(painter: &egui::Painter, rect: Rect, fraction: f32) {
    let p = pal();
    let rect = painter.round_rect_to_pixels(rect);
    let radius = rect.height() * 0.5;
    painter.rect_filled(rect, Rounding::same(radius), p.sunken);
    let f = fraction.clamp(0.0, 1.0);
    if f <= 0.0 {
        return;
    }
    let w = (rect.width() * f).max(rect.height());
    let fill = Rect::from_min_size(rect.min, Vec2::new(w.min(rect.width()), rect.height()));
    textured(painter, fill, radius, &bar_texture(painter.ctx(), &p));
}

pub fn marker(painter: &egui::Painter, rect: Rect) {
    let p = pal();
    theme::grad_rect(painter, rect, MARKER_RADIUS, p.mesh[1], p.mesh[2], Vec2::new(1.0, 1.0));
}

pub fn write_png(path: &std::path::Path, image: &ColorImage) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), image.size[0] as u32, image.size[1] as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    let bytes: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
    writer.write_image_data(&bytes).map_err(|e| e.to_string())
}
