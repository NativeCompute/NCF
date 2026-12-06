use std::sync::RwLock;

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, Margin, Mesh, Pos2, Rect, Rounding, Shape, Stroke, Vec2};

use crate::tokens::{self, Colors};

pub use crate::mesh::{cover_for, gradient_bar, grain, marker, mesh, mesh_image, write_png, MeshKind};

// palette here---

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pal {
    pub dark: bool,
    pub colors: Colors,
}

impl std::ops::Deref for Pal {
    type Target = Colors;
    fn deref(&self) -> &Colors {
        &self.colors
    }
}

impl Pal {
    pub fn group(&self, hue: usize) -> Color32 {
        self.colors.groups[hue % self.colors.groups.len()]
    }

    pub fn hover_fill(&self) -> Color32 {
        self.hover
    }

    pub fn bright(&self, i: usize) -> Color32 {
        self.colors.brights[i % self.colors.brights.len()]
    }

    pub fn tile(&self, i: usize) -> Color32 {
        self.colors.brights[i % 4]
    }

    pub fn selected(&self) -> (Color32, Color32) {
        (self.nav_on, self.nav_on_text)
    }

    pub fn pill(&self) -> Color32 {
        self.menu_bg
    }

    pub fn tag(&self, tone: Option<usize>) -> (Color32, Color32) {
        match tone {
            None => (self.text_2, self.sunken),
            Some(i) => self.tag_pair(i),
        }
    }

    pub fn tag_pair(&self, i: usize) -> (Color32, Color32) {
        let n = self.colors.tag_text.len();
        (self.colors.tag_text[i % n], self.colors.tag_soft[i % n])
    }

    pub fn avatar(&self, i: usize) -> Color32 {
        self.colors.avatars[i % self.colors.avatars.len()]
    }

    pub fn mesh(&self, i: usize) -> Color32 {
        self.colors.mesh[i % self.colors.mesh.len()]
    }

    pub fn scrim(&self) -> Color32 {
        self.colors.scrim
    }
}

pub fn css_rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    let m = |v: u8| ((v as u32 * a as u32 + 127) / 255) as u8;
    Color32::from_rgba_premultiplied(m(r), m(g), m(b), a)
}

pub fn palette(dark: bool) -> Pal {
    Pal { dark, colors: if dark { tokens::DARK } else { tokens::LIGHT } }
}

static CURRENT: RwLock<Option<Pal>> = RwLock::new(None);

pub fn pal() -> Pal {
    if let Ok(g) = CURRENT.read() {
        if let Some(p) = *g {
            return p;
        }
    }
    palette(true)
}

pub fn set_palette(dark: bool) {
    if let Ok(mut g) = CURRENT.write() {
        *g = Some(palette(dark));
    }
}

pub fn set_look(ctx: &egui::Context, dark: bool) {
    set_palette(dark);
    apply(ctx);
}

pub fn dark_for(a: crate::settings::Appearance, system: Option<bool>, probe: Option<bool>) -> bool {
    use crate::settings::Appearance;
    match a {
        Appearance::Light => false,
        Appearance::Dark => true,
        Appearance::System => system.or(probe).unwrap_or(true),
    }
}

pub fn forced() -> Option<bool> {
    match std::env::var("NCF_APPEARANCE").ok()?.trim() {
        "dark" => Some(true),
        "light" => Some(false),
        _ => None,
    }
}

pub fn system_dark(ctx: &egui::Context) -> Option<bool> {
    forced().or_else(|| ctx.system_theme().map(|t| t == egui::Theme::Dark))
}

pub fn desktop_dark() -> Option<bool> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        crate::platform::desktop_dark()
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

pub fn wants_dark(ctx: &egui::Context, a: crate::settings::Appearance) -> bool {
    let probe = if a == crate::settings::Appearance::System { desktop_dark() } else { None };
    dark_for(a, system_dark(ctx), probe)
}

pub fn follow(ctx: &egui::Context, a: crate::settings::Appearance) -> bool {
    let dark = wants_dark(ctx, a);
    let now = CURRENT.read().ok().and_then(|g| *g).map(|p| p.dark);
    if now == Some(dark) {
        return false;
    }
    set_look(ctx, dark);
    true
}

// metrics here---

pub const RADIUS: f32 = tokens::RADIUS;
pub const R_XS: f32 = tokens::RADIUS_XS;
pub const R_SM: f32 = tokens::RADIUS_SM;
pub const R_MD: f32 = tokens::RADIUS_MD;
pub const R_LG: f32 = tokens::RADIUS_LG;
pub const R_XL: f32 = tokens::RADIUS_XL;
pub const R_PILL: f32 = tokens::RADIUS_PILL;

pub const T_TITLE: f32 = tokens::SIZE_TITLE;
pub const T_H: f32 = tokens::SIZE_HEADING;
pub const T_BODY: f32 = tokens::SIZE_BODY;
pub const T_SM: f32 = tokens::SIZE_SMALL;
pub const T_LABEL: f32 = tokens::SIZE_LABEL;
pub const T_CAP: f32 = tokens::SIZE_CAPTION;
pub const T_MICRO: f32 = tokens::SIZE_MICRO;

pub const HUD_TRACKING: f32 = 0.8;

// colour math here---

pub fn luminance(c: Color32) -> f32 {
    let ch = |v: u8| {
        let s = v as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
}

pub fn over_ground(top: Color32, ground: Color32) -> Color32 {
    let k = 1.0 - top.a() as f32 / 255.0;
    let m = |t: u8, g: u8| (t as f32 + g as f32 * k).round().min(255.0) as u8;
    Color32::from_rgb(m(top.r(), ground.r()), m(top.g(), ground.g()), m(top.b(), ground.b()))
}

pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

pub fn wash(col: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), f(a.a(), b.a()))
}

pub fn lighten(col: Color32, t: f32) -> Color32 {
    mix(col, Color32::WHITE, t)
}

pub fn darken(col: Color32, t: f32) -> Color32 {
    mix(col, Color32::BLACK, t)
}

pub fn on(bg: Color32) -> Color32 {
    let l = 0.299 * bg.r() as f32 + 0.587 * bg.g() as f32 + 0.114 * bg.b() as f32;
    if l > 150.0 {
        Color32::from_rgb(0x10, 0x12, 0x11)
    } else {
        Color32::from_rgb(0xF4, 0xF7, 0xF5)
    }
}

pub fn tint(col: Color32, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0);
    let f = |v: u8| (v as f32 * k).round() as u8;
    Color32::from_rgba_premultiplied(f(col.r()), f(col.g()), f(col.b()), (255.0 * k).round() as u8)
}

pub fn hsl(h: f32, s: f32, l: f32) -> Color32 {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h.fract() + 1.0).fract() * 6.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c * 0.5;
    let to = |v: f32| ((v + m).clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgb(to(r), to(g), to(b))
}

// shapes here---

pub fn rounded_poly(rect: Rect, radius: f32) -> Vec<Pos2> {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
    if r <= 0.5 {
        return vec![rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
    }
    let steps = ((r * 0.9) as usize).clamp(5, 18);
    let mut pts = Vec::with_capacity(steps * 4 + 4);
    let corners = [
        (rect.right() - r, rect.top() + r, -std::f32::consts::FRAC_PI_2),
        (rect.right() - r, rect.bottom() - r, 0.0),
        (rect.left() + r, rect.bottom() - r, std::f32::consts::FRAC_PI_2),
        (rect.left() + r, rect.top() + r, std::f32::consts::PI),
    ];
    for (cx, cy, a0) in corners {
        for i in 0..=steps {
            let a = a0 + std::f32::consts::FRAC_PI_2 * (i as f32 / steps as f32);
            pts.push(Pos2::new(cx + a.cos() * r, cy + a.sin() * r));
        }
    }
    pts
}

pub fn fill_grad_poly(painter: &egui::Painter, pts: &[Pos2], a: Color32, b: Color32, dir: Vec2) {
    painter.add(grad_poly_shape(pts, a, b, dir));
}

pub fn grad_poly_shape(pts: &[Pos2], a: Color32, b: Color32, dir: Vec2) -> Shape {
    if pts.len() < 3 {
        return Shape::Noop;
    }
    let dir = if dir.length_sq() < 1e-6 { Vec2::new(0.0, 1.0) } else { dir.normalized() };
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for p in pts {
        let t = p.to_vec2().dot(dir);
        lo = lo.min(t);
        hi = hi.max(t);
    }
    let span = (hi - lo).max(0.0001);
    let at = |p: Pos2| -> Color32 { mix(a, b, (p.to_vec2().dot(dir) - lo) / span) };
    let mut centre = Vec2::ZERO;
    for p in pts {
        centre += p.to_vec2();
    }
    let centre = (centre / pts.len() as f32).to_pos2();
    let mut mesh = Mesh::default();
    mesh.colored_vertex(centre, at(centre));
    for p in pts {
        mesh.colored_vertex(*p, at(*p));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    const FEATHER: f32 = 0.9;
    let base = mesh.vertices.len() as u32;
    for p in pts {
        let out = (*p - centre).normalized() * FEATHER;
        mesh.colored_vertex(*p + out, wash(at(*p), 0));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        mesh.add_triangle(1 + i, base + i, base + j);
        mesh.add_triangle(1 + i, base + j, 1 + j);
    }
    Shape::mesh(mesh)
}

// surfaces here---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lift {
    Flat,
    Rest,
    Float,
    Lift,
}

pub fn shadow_set(lift: Lift) -> Option<tokens::Shadow> {
    let s = pal().shadows;
    match lift {
        Lift::Flat => None,
        Lift::Rest => Some(s.rest),
        Lift::Float => Some(s.float),
        Lift::Lift => Some(s.lift),
    }
}

pub fn shadow_layer(l: tokens::ShadowLayer) -> egui::epaint::Shadow {
    egui::epaint::Shadow { offset: Vec2::new(l.x, l.y), blur: l.blur, spread: l.spread, color: l.color }
}

pub fn shadow_of(lift: Lift) -> egui::epaint::Shadow {
    shadow_set(lift).map(|s| shadow_layer(s[0])).unwrap_or(egui::epaint::Shadow::NONE)
}

pub fn paint_shadow(painter: &egui::Painter, rect: Rect, radius: f32, s: tokens::Shadow) {
    for l in s {
        if l.color.a() > 0 {
            painter.add(shadow_layer(l).as_shape(rect, Rounding::same(radius)));
        }
    }
}

pub fn shadow(painter: &egui::Painter, rect: Rect, radius: f32, lift: Lift) {
    if let Some(s) = shadow_set(lift) {
        paint_shadow(painter, rect, radius, s);
    }
}

pub fn surface(painter: &egui::Painter, rect: Rect, radius: f32, lift: Lift) {
    let p = pal();
    shadow(painter, rect, radius, lift);
    painter.rect_filled(rect, Rounding::same(radius), p.deep);
    painter.rect_stroke(rect.shrink(0.5), Rounding::same(radius), Stroke::new(tokens::LINE, p.line));
}

pub fn tile(painter: &egui::Painter, rect: Rect, radius: f32, _i: usize) {
    surface(painter, rect, radius, Lift::Flat);
}

pub fn glass(painter: &egui::Painter, rect: Rect, radius: f32) {
    let p = pal();
    shadow(painter, rect, radius, Lift::Float);
    painter.rect_filled(rect, Rounding::same(radius), p.menu_bg);
    painter.rect_stroke(rect.shrink(0.5), Rounding::same(radius), Stroke::new(tokens::LINE, p.line_strong));
}

pub fn glass_highlight(_painter: &egui::Painter, _rect: Rect, _radius: f32) {}

pub fn glass_frame(radius: f32) -> egui::Frame {
    let p = pal();
    egui::Frame::none()
        .fill(p.menu_bg)
        .stroke(Stroke::new(tokens::LINE, p.line_strong))
        .rounding(Rounding::same(radius))
        .shadow(shadow_of(Lift::Float))
}

pub fn surface_frame(radius: f32, lift: Lift) -> egui::Frame {
    let p = pal();
    egui::Frame::none()
        .fill(p.deep)
        .stroke(Stroke::new(tokens::LINE, p.line))
        .rounding(Rounding::same(radius))
        .shadow(shadow_of(lift))
}

pub fn hover_surface(painter: &egui::Painter, rect: Rect, radius: f32, _accent: Color32, t: f32, on: bool) {
    let p = pal();
    let t = t.clamp(0.0, 1.0);
    if on {
        painter.rect_filled(rect, Rounding::same(radius), p.signal_soft_hi);
        return;
    }
    if t <= 0.005 {
        return;
    }
    painter.rect_filled(rect, Rounding::same(radius), wash(p.hover_fill(), (255.0 * t) as u8));
}

pub fn grad_rect(painter: &egui::Painter, rect: Rect, radius: f32, a: Color32, b: Color32, dir: Vec2) {
    fill_grad_poly(painter, &rounded_poly(rect, radius), a, b, dir);
}

pub fn panel_rounded(painter: &egui::Painter, rect: Rect, radius: f32) {
    surface(painter, rect, radius, Lift::Flat);
}

pub fn panel(painter: &egui::Painter, rect: Rect) {
    surface(painter, rect, R_MD, Lift::Flat);
}

pub fn top_edge(painter: &egui::Painter, rect: Rect) {
    let p = pal();
    if p.edge.a() > 0 {
        painter.line_segment(
            [rect.left_top() + Vec2::new(R_SM, 1.5), rect.right_top() + Vec2::new(-R_SM, 1.5)],
            Stroke::new(1.0_f32, p.edge),
        );
    }
}

pub fn panel_frame() -> egui::Frame {
    surface_frame(R_MD, Lift::Flat)
}

pub fn panel_box() -> egui::Frame {
    surface_frame(R_MD, Lift::Flat).inner_margin(Margin::symmetric(tokens::SPACE_6, tokens::SPACE_4 + 2.0))
}

pub fn focus_ring(painter: &egui::Painter, rect: Rect) {
    focus_ring_r(painter, rect, R_SM);
}

pub fn focus_ring_r(painter: &egui::Painter, rect: Rect, radius: f32) {
    let p = pal();
    let grow = tokens::FOCUS_OFFSET + tokens::FOCUS_RING * 0.5;
    painter.rect_stroke(rect.expand(grow), Rounding::same(radius + grow), Stroke::new(tokens::FOCUS_RING, p.focus));
}

// wallpaper here---

fn over(top: [f32; 4], bottom: [f32; 3]) -> [f32; 3] {
    let a = top[3];
    [top[0] * a + bottom[0] * (1.0 - a), top[1] * a + bottom[1] * (1.0 - a), top[2] * a + bottom[2] * (1.0 - a)]
}

fn rgbf(c: Color32) -> [f32; 4] {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0]
}

pub fn wallpaper_at(p: &Pal, u: f32, v: f32, w: f32, h: f32) -> Color32 {
    let (from, to) = (rgbf(p.wall_from), rgbf(p.wall_to));
    let t = ((u * w + v * h) / (w + h).max(1.0)).clamp(0.0, 1.0);
    let mut c = [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t, from[2] + (to[2] - from[2]) * t];
    let layers = [(tokens::WALL_C, p.wall_c), (tokens::WALL_B, p.wall_b), (tokens::WALL_A, p.wall_a), (tokens::GLOW, p.glow)];
    for (g, col) in layers {
        let col = rgbf(col);
        if col[3] <= 0.0 {
            continue;
        }
        let rx = (g[2] * w).max(1.0);
        let ry = (g[3] * h).max(1.0);
        let dx = (u - g[0]) * w / rx;
        let dy = (v - g[1]) * h / ry;
        let d = (dx * dx + dy * dy).sqrt();
        let k = (1.0 - d / g[4].max(0.01)).clamp(0.0, 1.0);
        if k > 0.0 {
            c = over([col[0], col[1], col[2], col[3] * k], c);
        }
    }
    let to = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgb(to(c[0]), to(c[1]), to(c[2]))
}

fn inside_round(rect: Rect, radius: f32, q: Pos2) -> Pos2 {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    if r <= 0.5 {
        return q;
    }
    let cx = q.x.clamp(rect.left() + r, rect.right() - r);
    let cy = q.y.clamp(rect.top() + r, rect.bottom() - r);
    let d = Vec2::new(q.x - cx, q.y - cy);
    let len = d.length();
    if len > r {
        Pos2::new(cx, cy) + d * (r / len)
    } else {
        q
    }
}

pub const WALL_STEP: f32 = 24.0;

pub fn wallpaper_shape(rect: Rect, radius: f32) -> Mesh {
    let p = pal();
    let mut mesh = Mesh::default();
    if rect.width() < 1.0 || rect.height() < 1.0 {
        return mesh;
    }
    let cols = (rect.width() / WALL_STEP).ceil().max(1.0) as u32;
    let rows = (rect.height() / WALL_STEP).ceil().max(1.0) as u32;
    for j in 0..=rows {
        for i in 0..=cols {
            let u = i as f32 / cols as f32;
            let v = j as f32 / rows as f32;
            let q = Pos2::new(rect.left() + u * rect.width(), rect.top() + v * rect.height());
            mesh.colored_vertex(inside_round(rect, radius, q), wallpaper_at(&p, u, v, rect.width(), rect.height()));
        }
    }
    let w = cols + 1;
    for j in 0..rows {
        for i in 0..cols {
            let a = j * w + i;
            mesh.add_triangle(a, a + 1, a + w);
            mesh.add_triangle(a + 1, a + w + 1, a + w);
        }
    }
    mesh
}

type WallKey = (i32, i32, bool, i32, Color32);

pub fn wallpaper(painter: &egui::Painter, rect: Rect, radius: f32) {
    wallpaper_faded(painter, rect, radius, 1.0);
}

pub fn wallpaper_faded(painter: &egui::Painter, rect: Rect, radius: f32, alpha: f32) {
    let p = pal();
    let key = (rect.width().round() as i32, rect.height().round() as i32, p.dark, (radius * 10.0) as i32, p.void);
    let id = egui::Id::new("ncf-wallpaper");
    let cached: Option<(WallKey, Mesh)> = painter.ctx().data(|d| d.get_temp(id));
    let mut mesh = match cached {
        Some((k, m)) if k == key => m,
        _ => {
            let m = wallpaper_shape(Rect::from_min_size(Pos2::ZERO, rect.size()), radius);
            painter.ctx().data_mut(|d| d.insert_temp(id, (key, m.clone())));
            m
        }
    };
    mesh.translate(rect.min.to_vec2());
    if alpha < 0.999 {
        for v in &mut mesh.vertices {
            v.color = v.color.gamma_multiply(alpha.clamp(0.0, 1.0));
        }
    }
    painter.add(Shape::mesh(mesh));
}

// text here---

pub fn tracked_text(painter: &egui::Painter, left_centre: Pos2, text: &str, font: egui::FontId, color: Color32, tracking: f32) -> f32 {
    let tracking = untracked(&font, tracking);
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat { font_id: font, color, extra_letter_spacing: tracking, ..Default::default() },
    );
    let galley = painter.ctx().fonts(|f| f.layout_job(job));
    let size = galley.rect.size();
    painter.galley(Pos2::new(left_centre.x, left_centre.y - size.y * 0.5), galley, color);
    (size.x - tracking).max(0.0)
}

pub fn display_galley(ctx: &egui::Context, text: &str, size: f32, color: Color32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat { font_id: font_display(size), color, extra_letter_spacing: display_tracking(size), ..Default::default() },
    );
    ctx.fonts(|f| f.layout_job(job))
}

pub fn tracked_width(ctx: &egui::Context, text: &str, font: egui::FontId, tracking: f32) -> f32 {
    let tracking = untracked(&font, tracking);
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, egui::TextFormat { font_id: font, extra_letter_spacing: tracking, ..Default::default() });
    let w = ctx.fonts(|f| f.layout_job(job)).rect.width();
    (w - tracking).max(0.0)
}

// visuals here---

pub fn apply(ctx: &egui::Context) {
    let p = pal();
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let r = Rounding::same(R_SM);
    v.override_text_color = Some(p.text);
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = p.menu_bg;
    v.extreme_bg_color = if p.dark { p.void } else { p.deep };
    v.faint_bg_color = p.panel_2;
    v.window_stroke = Stroke::new(tokens::LINE, p.line_strong);
    v.window_rounding = Rounding::same(R_XL);
    v.menu_rounding = Rounding::same(R_XS);
    v.selection.bg_fill = wash(p.signal, if p.dark { 110 } else { 80 });
    v.selection.stroke = Stroke::new(1.0_f32, p.signal_hi);
    v.hyperlink_color = p.signal_hi;
    v.popup_shadow = shadow_of(Lift::Float);
    v.window_shadow = shadow_of(Lift::Lift);
    v.text_cursor.stroke = Stroke::new(2.0_f32, p.signal_hi);

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.deep;
    w.noninteractive.weak_bg_fill = p.deep;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.line);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_2);
    w.noninteractive.rounding = r;
    w.inactive.bg_fill = p.panel_2;
    w.inactive.weak_bg_fill = p.panel_2;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, p.line_strong);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    w.inactive.rounding = r;
    w.hovered.bg_fill = p.panel_2;
    w.hovered.weak_bg_fill = p.panel_2;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, p.text_3);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    w.hovered.rounding = r;
    w.hovered.expansion = 0.0;
    w.active.bg_fill = p.signal_soft_hi;
    w.active.weak_bg_fill = p.signal_soft_hi;
    w.active.bg_stroke = Stroke::new(1.0_f32, p.signal_hi);
    w.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    w.active.rounding = r;
    w.open.bg_fill = p.panel_2;
    w.open.weak_bg_fill = p.panel_2;
    w.open.bg_stroke = Stroke::new(1.0_f32, p.line_strong);
    w.open.fg_stroke = Stroke::new(1.0_f32, p.text);
    w.open.rounding = r;

    ctx.all_styles_mut(|s| {
        s.visuals = v.clone();
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.button_padding = Vec2::new(12.0, 6.0);
        s.spacing.window_margin = Margin::same(20.0);
        s.spacing.menu_margin = Margin::same(6.0);
        s.spacing.scroll.bar_width = 8.0;
        s.spacing.scroll.floating = true;
        s.visuals.clip_rect_margin = 2.0;
    });
}

// fonts here---

const UI_REGULAR: &[u8] = include_bytes!("../fonts/NCFSans-Regular.ttf");
const UI_MEDIUM: &[u8] = include_bytes!("../fonts/NCFSans-Medium.ttf");
const UI_SEMIBOLD: &[u8] = include_bytes!("../fonts/NCFSans-SemiBold.ttf");
const UI_BOLD: &[u8] = include_bytes!("../fonts/NCFSans-Bold.ttf");
const DISPLAY: &[u8] = include_bytes!("../fonts/NCFSans-Display.ttf");
const HEADING: &[u8] = include_bytes!("../fonts/NCFSans-Heading.ttf");

pub const DISPLAY_FROM: f32 = 24.0;
pub const DISPLAY_TRACKING: f32 = tokens::FONT_DISPLAY.tracking;
pub const HEADING_TRACKING: f32 = tokens::FONT_HEADING.tracking;
pub const LABEL_LIFT: f32 = 0.0;
pub const EYEBROW_TRACKING: f32 = tokens::TYPE_EYEBROW.tracking;
pub const GROUP_TRACKING: f32 = tokens::TYPE_GROUP.tracking;

pub fn medium() -> FontFamily {
    FontFamily::Name("ui-medium".into())
}
pub fn semibold() -> FontFamily {
    FontFamily::Name("ui-semibold".into())
}
pub fn bold() -> FontFamily {
    FontFamily::Name("ui-bold".into())
}
pub fn extrabold() -> FontFamily {
    FontFamily::Name("ui-extrabold".into())
}
pub fn display() -> FontFamily {
    FontFamily::Name("display".into())
}
pub fn heading() -> FontFamily {
    FontFamily::Name("heading".into())
}
pub fn hud() -> FontFamily {
    FontFamily::Name("label".into())
}

pub fn font_definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    for (key, bytes) in [
        ("NcfSans", UI_REGULAR),
        ("NcfSansMedium", UI_MEDIUM),
        ("NcfSansSemiBold", UI_SEMIBOLD),
        ("NcfSansBold", UI_BOLD),
        ("NcfSansDisplay", DISPLAY),
        ("NcfSansHeading", HEADING),
    ] {
        fonts.font_data.insert(key.to_string(), FontData::from_static(bytes));
    }
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "NcfSans".to_string());
    fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "NcfSansMedium".to_string());
    let proportional = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (family, key) in [
        (medium(), "NcfSansMedium"),
        (semibold(), "NcfSansSemiBold"),
        (bold(), "NcfSansBold"),
        (extrabold(), "NcfSansBold"),
        (display(), "NcfSansDisplay"),
        (heading(), "NcfSansHeading"),
        (hud(), "NcfSansMedium"),
    ] {
        let mut stack = vec![key.to_string()];
        stack.extend(proportional.iter().filter(|k| *k != key).cloned());
        fonts.families.insert(family, stack);
    }
    fonts
}

pub fn add_font(fonts: &mut FontDefinitions, family: &str, key: &str, bytes: &'static [u8], mono_fallback: bool) {
    fonts.font_data.insert(key.to_string(), FontData::from_static(bytes));
    let base = if mono_fallback { FontFamily::Monospace } else { FontFamily::Proportional };
    let mut stack = vec![key.to_string()];
    stack.extend(fonts.families.get(&base).cloned().unwrap_or_default());
    fonts.families.insert(FontFamily::Name(family.into()), stack);
}

pub fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(font_definitions());
}

pub fn font(size: f32) -> egui::FontId {
    egui::FontId::proportional(size)
}
pub fn font_med(size: f32) -> egui::FontId {
    egui::FontId::new(size, medium())
}
pub fn font_semi(size: f32) -> egui::FontId {
    egui::FontId::new(size, semibold())
}
pub fn font_bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, bold())
}
pub fn font_mono(size: f32) -> egui::FontId {
    egui::FontId::monospace(size)
}
pub fn font_extra(size: f32) -> egui::FontId {
    egui::FontId::new(size, extrabold())
}
pub fn font_heading(size: f32) -> egui::FontId {
    egui::FontId::new(size, heading())
}
pub fn font_display(size: f32) -> egui::FontId {
    if size < DISPLAY_FROM {
        font_heading(size)
    } else {
        egui::FontId::new(size, display())
    }
}
pub fn display_tracking(size: f32) -> f32 {
    if size < DISPLAY_FROM {
        HEADING_TRACKING * size
    } else {
        DISPLAY_TRACKING * size
    }
}
pub fn font_hud(size: f32) -> egui::FontId {
    egui::FontId::new(size + LABEL_LIFT, hud())
}

pub fn font_eyebrow(size: f32) -> egui::FontId {
    egui::FontId::new(size, bold())
}

pub fn eyebrow_tracking(size: f32) -> f32 {
    EYEBROW_TRACKING * size
}

pub fn group_tracking(size: f32) -> f32 {
    GROUP_TRACKING * size
}

pub fn type_family(style: tokens::TypeStyle) -> FontFamily {
    match (style.width, style.weight) {
        (110.., _) if style.size >= DISPLAY_FROM => display(),
        (101.., _) => heading(),
        (_, 0..=449) => FontFamily::Proportional,
        (_, 450..=549) => medium(),
        (_, 550..=649) => semibold(),
        _ => bold(),
    }
}

pub fn font_type(style: tokens::TypeStyle) -> egui::FontId {
    egui::FontId::new(style.size, type_family(style))
}

pub fn type_tracking(style: tokens::TypeStyle) -> f32 {
    style.tracking * style.size
}

pub fn type_text(text: &str, style: tokens::TypeStyle) -> std::borrow::Cow<'_, str> {
    if style.upper {
        std::borrow::Cow::Owned(text.to_uppercase())
    } else {
        std::borrow::Cow::Borrowed(text)
    }
}

pub fn type_galley(ctx: &egui::Context, text: &str, style: tokens::TypeStyle, color: Color32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &type_text(text, style),
        0.0,
        egui::TextFormat {
            font_id: font_type(style),
            color,
            extra_letter_spacing: type_tracking(style),
            line_height: Some(style.size * style.line),
            ..Default::default()
        },
    );
    ctx.fonts(|f| f.layout_job(job))
}

fn untracked(font: &egui::FontId, tracking: f32) -> f32 {
    if font.family == hud() {
        0.0
    } else {
        tracking
    }
}
