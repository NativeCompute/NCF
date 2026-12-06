#![allow(dead_code)]

use eframe::egui::{self, Align, Color32, Layout, Pos2, Rect, Response, Sense, Stroke, Vec2};

use crate::anim;
use crate::icons::{self, Icon};
use crate::theme::{self, pal};
use crate::tokens;

pub use crate::parts::{avatar, dialog, lane, link_arrow, palette, palette_filter, tile, tile_frame, tile_header, update_box, Card, Dialog, DialogOut, Lead, Note, PaletteItem, PaletteState, Row, Trailing, AVATAR, DIALOG_FOOT, DIALOG_GAP, DIALOG_HEAD, PALETTE_GROUP_W, PALETTE_ITEM_H, PALETTE_LIST_MAX, PALETTE_TOP};

// pieces here---

pub fn ghost_slot(ui: &egui::Ui, rect: Rect, hot: bool, on: bool) {
    let p = pal();
    let t = anim::ease(ui.ctx(), rect.min.x as i32 * 7919 + rect.min.y as i32, hot, anim::HOVER);
    theme::hover_surface(ui.painter(), rect, theme::R_SM.min(rect.height() * 0.5), p.signal, t, on);
}

pub fn rule(ui: &mut egui::Ui, height: f32) {
    let p = pal();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, height), Sense::hover());
    ui.painter()
        .line_segment([rect.center_top(), rect.center_bottom()], Stroke::new(1.0_f32, p.line));
}

pub fn wipe(painter: &egui::Painter, rect: Rect, t: f32, color: Color32) {
    let t = anim::ease_out_expo(t.clamp(0.0, 1.0));
    if t <= 0.002 {
        return;
    }
    let filled = Rect::from_min_max(rect.min, Pos2::new(rect.left() + rect.width() * t, rect.max.y));
    painter.rect_filled(filled, egui::Rounding::same(rect.height() * 0.5), color);
}

// states here---

pub const DISABLED: f32 = 0.45;

pub fn keyboard_mode(ctx: &egui::Context) -> bool {
    let id = egui::Id::new("ncf-keyboard-mode");
    let (pointer, tab) = ctx.input(|i| (i.pointer.any_pressed(), i.key_pressed(egui::Key::Tab)));
    let mut on = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if pointer {
        on = false;
    } else if tab {
        on = true;
    }
    ctx.data_mut(|d| d.insert_temp(id, on));
    on
}

pub fn focus(ui: &egui::Ui, resp: &Response, rect: Rect, radius: f32) {
    if resp.has_focus() && keyboard_mode(ui.ctx()) {
        theme::focus_ring_r(ui.painter(), rect, radius);
    }
}

pub fn nudge(resp: &Response) -> Vec2 {
    if resp.enabled() && resp.sense.click && resp.is_pointer_button_down_on() {
        Vec2::new(0.0, 1.0)
    } else {
        Vec2::ZERO
    }
}

pub fn pointing(ui: &egui::Ui, resp: &Response) {
    if resp.hovered() && resp.enabled() && resp.sense.click {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

fn faded(ui: &egui::Ui, enabled: bool) -> egui::Painter {
    let mut painter = ui.painter().clone();
    if !enabled {
        painter.multiply_opacity(DISABLED);
    }
    painter
}

// tooltips here---

pub const TIP_GAP: f32 = 8.0;
pub const TIP_PAD: Vec2 = Vec2::new(9.0, 7.0);

pub fn tip_text(name: &str, chord: Option<&egui::KeyboardShortcut>) -> String {
    match chord {
        Some(c) => format!("{name} · {}", crate::keys::label(c)),
        None => name.to_string(),
    }
}

pub fn tip(resp: Response, name: &str, chord: Option<&egui::KeyboardShortcut>) -> Response {
    if name.is_empty() {
        return resp;
    }
    let ctx = resp.ctx.clone();
    let id = resp.id.with("ncf-tip");
    let showing = resp.hovered() && !ctx.input(|i| i.pointer.any_down()) && ctx.dragged_id().is_none();
    let since: Option<f64> = ctx.data(|d| d.get_temp(id));
    if !showing {
        if since.is_some() {
            ctx.data_mut(|d| d.remove::<f64>(id));
        }
        return resp;
    }
    let now = ctx.input(|i| i.time);
    let start = since.unwrap_or(now);
    if since.is_none() {
        ctx.data_mut(|d| d.insert_temp(id, now));
    }
    let wait = ctx.style().interaction.tooltip_delay as f64 - (now - start);
    if wait > 0.0 && !ctx.memory(|m| m.everything_is_visible()) {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        return resp;
    }
    paint_tip(&ctx, resp.rect, &tip_text(name, chord));
    resp
}

pub fn tip_rect(screen: Rect, target: Rect, size: Vec2) -> Rect {
    let mut min = Pos2::new(target.center().x - size.x * 0.5, target.bottom() + TIP_GAP);
    if min.y + size.y > screen.bottom() - 4.0 {
        min.y = target.top() - TIP_GAP - size.y;
    }
    min.x = min.x.clamp(screen.left() + 4.0, (screen.right() - 4.0 - size.x).max(screen.left() + 4.0));
    Rect::from_min_size(min, size)
}

pub fn paint_tip(ctx: &egui::Context, target: Rect, text: &str) -> Rect {
    let p = pal();
    let galley = ctx.fonts(|f| f.layout_no_wrap(text.to_string(), theme::font_med(theme::T_CAP), p.tooltip_text));
    let rect = tip_rect(ctx.screen_rect(), target, galley.rect.size() + TIP_PAD * 2.0);
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("ncf-tip")));
    theme::shadow(&painter, rect, theme::R_XS, theme::Lift::Float);
    painter.rect_filled(rect, egui::Rounding::same(theme::R_XS), p.tooltip);
    painter.galley(rect.min + TIP_PAD, galley, p.tooltip_text);
    rect
}

// buttons here---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Sm,
    Md,
    Lg,
}

impl Size {
    pub fn height(self) -> f32 {
        match self {
            Size::Sm => tokens::LAYOUT_CONTROL_SM_H,
            Size::Md => tokens::LAYOUT_CONTROL_H,
            Size::Lg => tokens::LAYOUT_CONTROL_LG_H,
        }
    }

    pub fn pad(self) -> f32 {
        match self {
            Size::Sm => 12.0,
            Size::Md => 16.0,
            Size::Lg => 22.0,
        }
    }

    pub fn type_style(self) -> tokens::TypeStyle {
        match self {
            Size::Sm => tokens::TYPE_BUTTON_SM,
            Size::Md => tokens::TYPE_BUTTON,
            Size::Lg => tokens::TYPE_BUTTON_LG,
        }
    }

    pub fn icon(self) -> f32 {
        match self {
            Size::Sm => 14.0,
            Size::Md => 16.0,
            Size::Lg => 18.0,
        }
    }
}

pub const BUTTON_H: f32 = tokens::LAYOUT_CONTROL_H;
pub const BUTTON_GAP: f32 = 8.0;
pub const SPINNER: f32 = 14.0;

pub fn button_colors(kind: Kind, hot: f32) -> (Color32, Color32, Color32) {
    let p = pal();
    match kind {
        Kind::Primary => (theme::mix(p.signal, p.signal_deep, hot), Color32::TRANSPARENT, p.ink),
        Kind::Secondary => (theme::mix(p.deep, p.hover_fill(), hot), p.line_strong, p.text),
        Kind::Ghost => (theme::wash(p.hover_fill(), (255.0 * hot) as u8), Color32::TRANSPARENT, theme::mix(p.text_2, p.text, hot)),
        Kind::Danger => (theme::mix(p.danger, theme::mix(p.danger, Color32::BLACK, 0.1), hot), Color32::TRANSPARENT, p.on_danger),
    }
}

pub fn busy_spinner(painter: &egui::Painter, centre: Pos2, t: f64, ring: Color32, arc: Color32) {
    let r = SPINNER * 0.5 - 1.0;
    painter.circle_stroke(centre, r, Stroke::new(2.0_f32, ring));
    let turn = ((t / tokens::MOTION_SPIN as f64).fract() as f32) * std::f32::consts::TAU;
    let steps = 16;
    let pts: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let a = turn - std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32;
            Pos2::new(centre.x + a.cos() * r, centre.y + a.sin() * r)
        })
        .collect();
    painter.add(egui::Shape::line(pts, Stroke::new(2.0_f32, arc)));
}

pub struct Btn<'a> {
    label: &'a str,
    kind: Kind,
    size: Size,
    icon: Option<Icon>,
    busy: bool,
    enabled: bool,
    tip: &'a str,
    chord: Option<&'a egui::KeyboardShortcut>,
    width: Option<f32>,
    id: Option<egui::Id>,
}

impl<'a> Btn<'a> {
    pub fn new(label: &'a str) -> Btn<'a> {
        Btn { label, kind: Kind::Secondary, size: Size::Md, icon: None, busy: false, enabled: true, tip: "", chord: None, width: None, id: None }
    }

    pub fn primary(label: &'a str) -> Btn<'a> {
        Btn::new(label).kind(Kind::Primary)
    }

    pub fn ghost(label: &'a str) -> Btn<'a> {
        Btn::new(label).kind(Kind::Ghost)
    }

    pub fn danger(label: &'a str) -> Btn<'a> {
        Btn::new(label).kind(Kind::Danger)
    }

    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: impl Into<Option<Icon>>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn tip(mut self, name: &'a str, chord: Option<&'a egui::KeyboardShortcut>) -> Self {
        self.tip = name;
        self.chord = chord;
        self
    }

    pub fn width(mut self, width: impl Into<Option<f32>>) -> Self {
        self.width = width.into();
        self
    }

    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    pub fn natural_width(&self, ctx: &egui::Context) -> f32 {
        let text = theme::tracked_width(ctx, self.label, theme::font_type(self.size.type_style()), 0.0);
        let lead = if self.busy { SPINNER + BUTTON_GAP } else if self.icon.is_some() { self.size.icon() + BUTTON_GAP } else { 0.0 };
        let lead = if self.label.is_empty() { lead - BUTTON_GAP } else { lead };
        (text + lead.max(0.0) + self.size.pad() * 2.0).max(self.size.height())
    }

    pub fn show(self, ui: &mut egui::Ui) -> Response {
        let enabled = self.enabled && ui.is_enabled();
        let live = enabled && !self.busy;
        let sense = if live { Sense::click() } else { Sense::hover() };
        let h = self.size.height();
        let w = self.width.unwrap_or_else(|| self.natural_width(ui.ctx()));
        let (rect, resp) = match self.id {
            Some(id) => {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                (rect, ui.interact(rect, id, sense))
            }
            None => ui.allocate_exact_size(Vec2::new(w, h), sense),
        };
        if ui.is_rect_visible(rect) {
            let hot = anim::ease(ui.ctx(), resp.id, resp.hovered() && live, tokens::MOTION_QUICK);
            let painter = faded(ui, enabled);
            let body = rect.translate(nudge(&resp));
            let (fill, edge, ink) = button_colors(self.kind, hot);
            let round = egui::Rounding::same(theme::R_SM);
            if self.kind == Kind::Primary {
                theme::paint_shadow(&painter, body, theme::R_SM, pal().shadows.btn);
            }
            painter.rect_filled(body, round, fill);
            if edge.a() > 0 {
                painter.rect_stroke(body.shrink(0.5), round, Stroke::new(tokens::LINE, edge));
            }
            let font = theme::font_type(self.size.type_style());
            let galley = painter.layout_no_wrap(self.label.to_string(), font, ink);
            let side = if self.busy { SPINNER } else { self.size.icon() };
            let lead = if self.busy || self.icon.is_some() { side + if self.label.is_empty() { 0.0 } else { BUTTON_GAP } } else { 0.0 };
            let mut x = body.center().x - (galley.rect.width() + lead) * 0.5;
            let cy = body.center().y;
            if self.busy {
                let p = pal();
                let (ring, arc) = match self.kind {
                    Kind::Primary | Kind::Danger => (theme::wash(ink, 90), ink),
                    _ => (p.line_strong, p.signal),
                };
                busy_spinner(&painter, Pos2::new(x + side * 0.5, cy), ui.input(|i| i.time), ring, arc);
                anim::keep_going(ui.ctx());
            } else if let Some(i) = self.icon {
                icons::draw(&painter, Rect::from_center_size(Pos2::new(x + side * 0.5, cy), Vec2::splat(side)), i, ink);
            }
            x += lead;
            painter.galley(Pos2::new(x, cy - galley.rect.height() * 0.5), galley, ink);
            focus(ui, &resp, rect, theme::R_SM);
            pointing(ui, &resp);
        }
        tip(resp, self.tip, self.chord)
    }
}

pub fn button(ui: &mut egui::Ui, label: &str, icon: Option<Icon>, accent: bool) -> bool {
    button_sized(ui, label, icon, accent, None)
}

pub fn button_sized(
    ui: &mut egui::Ui,
    label: &str,
    icon: Option<Icon>,
    accent: bool,
    width: Option<f32>,
) -> bool {
    button_response(ui, label, icon, accent, width).clicked()
}

pub fn button_response(
    ui: &mut egui::Ui,
    label: &str,
    icon: Option<Icon>,
    accent: bool,
    width: Option<f32>,
) -> Response {
    Btn::new(label).kind(if accent { Kind::Primary } else { Kind::Secondary }).icon(icon).width(width).show(ui)
}

pub fn quiet_button(ui: &mut egui::Ui, label: &str, icon: Option<Icon>) -> bool {
    Btn::ghost(label).size(Size::Sm).icon(icon).show(ui).clicked()
}

pub const ICON_BUTTON: f32 = tokens::LAYOUT_CONTROL_H;
pub const ICON_BUTTON_SM: f32 = tokens::LAYOUT_CONTROL_SM_H;

pub fn icon_side(size: f32) -> f32 {
    if size >= ICON_BUTTON {
        18.0
    } else if size >= ICON_BUTTON_SM {
        16.0
    } else {
        (size * 0.57).round()
    }
}

pub fn icon_button(ui: &mut egui::Ui, icon: Icon, tip: &str, size: f32) -> bool {
    icon_button_full(ui, icon, tip, size, None, None)
}

pub fn icon_button_chord(ui: &mut egui::Ui, icon: Icon, name: &str, chord: &egui::KeyboardShortcut, size: f32) -> bool {
    icon_button_response(ui, icon, name, Some(chord), size, None, None).clicked()
}

pub fn icon_button_tinted(
    ui: &mut egui::Ui,
    icon: Icon,
    tip: &str,
    size: f32,
    tint: Option<Color32>,
) -> bool {
    icon_button_full(ui, icon, tip, size, tint, None)
}

pub fn icon_button_full(
    ui: &mut egui::Ui,
    icon: Icon,
    tip: &str,
    size: f32,
    tint: Option<Color32>,
    id: Option<egui::Id>,
) -> bool {
    icon_button_response(ui, icon, tip, None, size, tint, id).clicked()
}

pub fn icon_button_response(
    ui: &mut egui::Ui,
    icon: Icon,
    name: &str,
    chord: Option<&egui::KeyboardShortcut>,
    size: f32,
    tint: Option<Color32>,
    id: Option<egui::Id>,
) -> Response {
    let p = pal();
    let (rect, resp) = match id {
        Some(id) => {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            let resp = ui.interact(rect, id, Sense::click());
            (rect, resp)
        }
        None => ui.allocate_exact_size(Vec2::splat(size), Sense::click()),
    };
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
    let radius = theme::R_SM.min(size * 0.5);
    let body = rect.translate(nudge(&resp));
    theme::hover_surface(ui.painter(), body, radius, p.signal, hot, false);
    let ink = theme::mix(tint.unwrap_or(p.text_2), tint.unwrap_or(p.text), hot);
    icons::draw(ui.painter(), Rect::from_center_size(body.center(), Vec2::splat(icon_side(size))), icon, ink);
    focus(ui, &resp, rect, radius);
    tip(resp, name, chord)
}

// labels and chips here---

pub fn hud(ui: &mut egui::Ui, text: &str, color: Option<Color32>) -> Response {
    let p = pal();
    let col = color.unwrap_or(p.text_3);
    let font = theme::font_type(tokens::TYPE_CHIP);
    let w = theme::tracked_width(ui.ctx(), text, font.clone(), 0.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
    theme::tracked_text(ui.painter(), Pos2::new(rect.left(), rect.center().y), text, font, col, 0.0);
    resp
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chip {
    Neutral,
    Info,
}

pub const CHIP_H: f32 = 24.0;
pub const CHIP_PAD: f32 = 9.0;

pub fn chip_size(ctx: &egui::Context, text: &str) -> Vec2 {
    Vec2::new(theme::tracked_width(ctx, text, theme::font_type(tokens::TYPE_CHIP), 0.0) + CHIP_PAD * 2.0, CHIP_H)
}

pub fn chip_colors(kind: Chip, hot: f32) -> (Color32, Color32, Color32) {
    let p = pal();
    match kind {
        Chip::Neutral => (theme::wash(p.hover_fill(), (255.0 * hot) as u8), theme::mix(p.line, p.line_strong, hot), theme::mix(p.text_2, p.text, hot)),
        Chip::Info => (p.info_soft, Color32::TRANSPARENT, p.info_text),
    }
}

fn chip_full(ui: &mut egui::Ui, text: &str, kind: Chip, click: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(chip_size(ui.ctx(), text), if click { Sense::click() } else { Sense::hover() });
    let hot = if click { anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK) } else { 0.0 };
    let (fill, edge, ink) = chip_colors(kind, hot);
    let body = rect.translate(nudge(&resp));
    let round = egui::Rounding::same(CHIP_H * 0.5);
    ui.painter().rect_filled(body, round, fill);
    if edge.a() > 0 {
        ui.painter().rect_stroke(body.shrink(0.5), round, Stroke::new(tokens::LINE, edge));
    }
    theme::tracked_text(ui.painter(), Pos2::new(body.left() + CHIP_PAD, body.center().y), text, theme::font_type(tokens::TYPE_CHIP), ink, 0.0);
    if click {
        focus(ui, &resp, rect, CHIP_H * 0.5);
        pointing(ui, &resp);
    }
    resp
}

pub fn chip(ui: &mut egui::Ui, text: &str, kind: Chip) -> Response {
    chip_full(ui, text, kind, false)
}

pub fn chip_button(ui: &mut egui::Ui, text: &str) -> bool {
    chip_full(ui, text, Chip::Neutral, true).clicked()
}

pub fn stat(ui: &mut egui::Ui, value: &str, unit: &str) -> Response {
    let p = pal();
    let strong = theme::font_bold(STATUS_TEXT);
    let soft = theme::font(STATUS_TEXT);
    let vw = theme::tracked_width(ui.ctx(), value, strong.clone(), 0.0);
    let uw = if unit.is_empty() { 0.0 } else { theme::tracked_width(ui.ctx(), unit, soft.clone(), 0.0) + 4.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(vw + uw, 18.0), Sense::hover());
    theme::tracked_text(ui.painter(), Pos2::new(rect.left(), rect.center().y), value, strong, p.text, 0.0);
    if !unit.is_empty() {
        theme::tracked_text(ui.painter(), Pos2::new(rect.left() + vw + 4.0, rect.center().y), unit, soft, p.text_2, 0.0);
    }
    resp
}

// switch here---

pub const SWITCH: Vec2 = Vec2::new(44.0, 26.0);
pub const KNOB: f32 = 20.0;

pub fn paint_switch(ui: &egui::Ui, rect: Rect, id: egui::Id, on: bool, hot: f32) {
    let p = pal();
    let t = anim::ease(ui.ctx(), id.with("on"), on, tokens::MOTION_QUICK);
    let off = theme::mix(p.switch_off, p.text_3, hot * 0.5);
    ui.painter().rect_filled(rect, egui::Rounding::same(rect.height() * 0.5), theme::mix(off, p.signal, t));
    let inset = (rect.height() - KNOB) * 0.5;
    let c = Pos2::new(rect.left() + inset + KNOB * 0.5 + t * (rect.width() - inset * 2.0 - KNOB), rect.center().y);
    let knob = Rect::from_center_size(c, Vec2::splat(KNOB));
    theme::shadow(ui.painter(), knob, KNOB * 0.5, theme::Lift::Rest);
    ui.painter().circle_filled(c, KNOB * 0.5, theme::mix(Color32::WHITE, p.ink, t));
}

pub fn toggle(ui: &mut egui::Ui, on: &mut bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(SWITCH, Sense::click());
    if resp.clicked() {
        *on = !*on;
    }
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
    paint_switch(ui, rect, resp.id, *on, hot);
    focus(ui, &resp, rect, SWITCH.y * 0.5);
    pointing(ui, &resp);
    resp.clicked()
}

pub fn toggle_row(ui: &mut egui::Ui, label: &str, hint: &str, on: &mut bool) -> bool {
    let p = pal();
    let w = ui.available_width();
    let pad = tokens::LAYOUT_SETTINGS_ROW_PAD;
    let room = (w - SWITCH.x - 16.0).max(40.0);
    let label_g = ui.painter().layout(label.to_string(), theme::font_med(theme::T_BODY), p.text, room);
    let hint_g = (!hint.is_empty()).then(|| ui.painter().layout(hint.to_string(), theme::font(theme::T_CAP), p.text_3, room));
    let text_h = label_g.rect.height() + hint_g.as_ref().map(|g| g.rect.height() + 2.0).unwrap_or(0.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, text_h.max(SWITCH.y) + pad * 2.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
    }
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
    let mut y = rect.center().y - text_h * 0.5;
    let lh = label_g.rect.height();
    ui.painter().galley(Pos2::new(rect.left(), y), label_g, p.text);
    y += lh + 2.0;
    if let Some(g) = hint_g {
        ui.painter().galley(Pos2::new(rect.left(), y), g, p.text_3);
    }
    let switch = Rect::from_min_size(Pos2::new(rect.right() - SWITCH.x, rect.center().y - SWITCH.y * 0.5), SWITCH);
    paint_switch(ui, switch, resp.id, *on, hot);
    let y = rect.bottom() - 0.5;
    ui.painter().line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(tokens::LINE, p.line));
    focus(ui, &resp, switch, SWITCH.y * 0.5);
    pointing(ui, &resp);
    resp.clicked()
}

pub fn slider(ui: &mut egui::Ui, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
    let p = pal();
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::click_and_drag());
    let (lo, hi) = (*range.start(), *range.end());
    let span = (hi - lo).max(0.0001);

    const KNOB: f32 = 8.0;
    let x0 = rect.left() + KNOB;
    let x1 = rect.right() - KNOB;

    let mut changed = false;
    if resp.dragged() || resp.clicked() {
        if let Some(q) = ui.ctx().pointer_interact_pos() {
            let t = ((q.x - x0) / (x1 - x0)).clamp(0.0, 1.0);
            let next = lo + t * span;
            if (next - *value).abs() > f32::EPSILON {
                *value = next;
                changed = true;
            }
        }
    }
    let t = ((*value - lo) / span).clamp(0.0, 1.0);
    let knob = Pos2::new(x0 + t * (x1 - x0), rect.center().y);

    let track = Rect::from_min_max(
        Pos2::new(rect.left(), rect.center().y - 2.0),
        Pos2::new(rect.right(), rect.center().y + 2.0),
    );
    ui.painter().rect_filled(track, egui::Rounding::same(2.0), p.line_strong);
    let filled = Rect::from_min_max(track.min, Pos2::new(knob.x, track.max.y));
    ui.painter().rect_filled(filled, egui::Rounding::same(2.0), p.signal);

    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered() || resp.dragged(), anim::HOVER);
    let side = KNOB * 2.0 + 2.0 * hot;
    let dot = Rect::from_center_size(knob, Vec2::splat(side));
    theme::shadow(ui.painter(), dot, side * 0.5, theme::Lift::Rest);
    ui.painter().circle_filled(knob, side * 0.5, Color32::WHITE);
    ui.painter().circle_stroke(knob, side * 0.5 - 0.5, Stroke::new(1.0_f32, p.line_strong));
    changed
}

pub fn link(ui: &mut egui::Ui, text: &str) -> bool {
    let p = pal();
    let font = theme::font_med(theme::T_SM);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, Color32::PLACEHOLDER);
    let (rect, resp) = ui.allocate_exact_size(galley.rect.size(), Sense::click());
    let hot = resp.hovered();
    let ink = if hot { p.text } else { p.signal_hi };
    ui.painter().galley(rect.min, galley, ink);
    if hot {
        let y = rect.bottom() - 0.5;
        ui.painter().line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(1.0_f32, ink));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

pub fn maker_line(ui: &mut egui::Ui, rect: Rect, centre: bool, app_name: &str) -> bool {
    let p = pal();
    let text = &format!("{app_name} by");
    let font = theme::font_hud(theme::T_MICRO);
    let logo_h = (theme::T_MICRO * 1.3).round();
    let text_w = theme::tracked_width(ui.ctx(), text, font.clone(), 0.8);
    let gap = 7.0;
    let width = text_w + gap + crate::mark::logo_width(logo_h);
    let left = if centre { rect.center().x - width * 0.5 } else { rect.left() + 3.0 };
    let hit = Rect::from_min_size(Pos2::new(left, rect.center().y - 8.0), Vec2::new(width, 16.0));
    let resp = ui.interact(hit, ui.id().with(("ncf-maker", rect.min.x as i32, rect.min.y as i32)), Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), anim::HOVER);
    let ink = theme::mix(p.text_3, p.text, hot);
    theme::tracked_text(ui.painter(), Pos2::new(left, rect.center().y), text, font, ink, 0.8);
    crate::mark::logo(ui.painter(), Pos2::new(left + text_w + gap, rect.center().y), logo_h, ink);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

pub fn logo_link(ui: &mut egui::Ui, height: f32, tint: Color32) -> bool {
    let p = pal();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(crate::mark::logo_width(height), height), Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), anim::HOVER);
    crate::mark::logo(ui.painter(), rect.left_center(), height, theme::mix(tint, p.signal_hi, hot));
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

pub fn open_site(ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = ctx;
        crate::platform::open(crate::tokens::BRAND_URL);
    }
    #[cfg(target_arch = "wasm32")]
    ctx.open_url(egui::OpenUrl::new_tab(crate::tokens::BRAND_URL));
}

pub fn logo(ui: &mut egui::Ui, height: f32, tint: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(crate::mark::logo_width(height), height), Sense::hover());
    crate::mark::logo(ui.painter(), rect.left_center(), height, tint);
    resp
}

pub const SETTINGS_NAV_W: f32 = 150.0;

pub fn vertical_tabs(ui: &mut egui::Ui, options: &[(&str, Icon)], current: usize) -> Option<usize> {
    let p = pal();
    ui.spacing_mut().item_spacing.y = 2.0;
    let mut picked = None;
    for (i, (label, icon)) in options.iter().enumerate() {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
        let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
        let lit = anim::ease(ui.ctx(), resp.id.with("on"), i == current, tokens::MOTION_QUICK);
        nav_fill(ui.painter(), rect, theme::R_XS, hot, lit);
        let ink = theme::mix(theme::mix(p.text_2, p.text, hot), p.nav_on_text, lit);
        icons::draw(ui.painter(), Rect::from_center_size(Pos2::new(rect.left() + 10.0 + 8.0, rect.center().y), Vec2::splat(16.0)), *icon, ink);
        ui.painter().text(Pos2::new(rect.left() + 36.0, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::font_type(tokens::TYPE_LABEL), ink);
        focus(ui, &resp, rect, theme::R_XS);
        pointing(ui, &resp);
        if resp.clicked() {
            picked = Some(i);
        }
    }
    picked
}

pub fn scrim(ctx: &egui::Context, id: &str, t: f32) -> bool {
    let screen = ctx.screen_rect();
    let mut clicked = false;
    egui::Area::new(egui::Id::new(id))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let s = pal().scrim();
            ui.painter().rect_filled(rect, egui::Rounding::ZERO, theme::wash(s, (s.a() as f32 * t.clamp(0.0, 1.0)) as u8));
            clicked = resp.clicked();
        });
    clicked
}

// text roles here---

pub fn display_text(text: &str, size: f32, color: Color32) -> egui::RichText {
    egui::RichText::new(text).font(theme::font_display(size)).extra_letter_spacing(theme::display_tracking(size)).color(color)
}

pub fn giant(ui: &mut egui::Ui, text: &str, size: f32) -> Response {
    let p = pal();
    ui.add(egui::Label::new(display_text(text, size, p.text)).extend())
}

pub fn giant_fit(ui: &mut egui::Ui, text: &str, max: f32, min: f32, room: f32) -> Response {
    let p = pal();
    let full = theme::tracked_width(ui.ctx(), text, theme::font_display(max), theme::display_tracking(max));
    let size = if full <= room { max } else { (max * room / full * 0.97).max(min) };
    let shown = elide_to_width(ui.ctx(), text, theme::font_display(size), theme::display_tracking(size), room);
    ui.add(egui::Label::new(display_text(&shown, size, p.text)).extend())
}

pub fn heading(ui: &mut egui::Ui, text: &str) -> Response {
    let p = pal();
    ui.label(egui::RichText::new(text).font(theme::font_heading(theme::T_H)).extra_letter_spacing(theme::display_tracking(theme::T_H)).color(p.text))
}

pub fn big_number(ui: &mut egui::Ui, text: &str, size: f32, color: Color32) -> Response {
    ui.add(egui::Label::new(display_text(text, size, color)).extend())
}

pub const EYEBROW_SIZE: f32 = theme::T_CAP;

pub fn eyebrow_text(painter: &egui::Painter, left_centre: Pos2, text: &str, color: Color32) -> f32 {
    theme::tracked_text(painter, left_centre, &text.to_uppercase(), theme::font_eyebrow(EYEBROW_SIZE), color, theme::eyebrow_tracking(EYEBROW_SIZE))
}

pub fn eyebrow_width(ctx: &egui::Context, text: &str) -> f32 {
    theme::tracked_width(ctx, &text.to_uppercase(), theme::font_eyebrow(EYEBROW_SIZE), theme::eyebrow_tracking(EYEBROW_SIZE))
}

pub fn body(ui: &mut egui::Ui, text: &str) -> Response {
    let p = pal();
    ui.label(egui::RichText::new(text).font(theme::font(theme::T_SM)).color(p.text_2))
}

pub fn caption(ui: &mut egui::Ui, text: &str) -> Response {
    let p = pal();
    ui.label(egui::RichText::new(text).font(theme::font(theme::T_CAP)).color(p.text_3))
}

pub fn eyebrow(ui: &mut egui::Ui, text: &str) -> Response {
    let p = pal();
    let w = eyebrow_width(ui.ctx(), text);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
    eyebrow_text(ui.painter(), Pos2::new(rect.left(), rect.center().y), text, p.text_3);
    resp
}

// fields here---

pub const FIELD_PAD: f32 = 12.0;
pub const FIELD_ICON_PAD: f32 = 38.0;
pub const FIELD_LABEL_GAP: f32 = 6.0;
pub const HALO: f32 = 3.0;

pub fn field_frame(painter: &egui::Painter, rect: Rect, focused: f32, hot: f32, error: bool) {
    let p = pal();
    let round = egui::Rounding::same(theme::R_SM);
    if focused > 0.01 {
        let halo = if error { p.danger_soft } else { p.signal_soft };
        let grow = HALO * 0.5;
        painter.rect_stroke(rect.expand(grow), egui::Rounding::same(theme::R_SM + grow), Stroke::new(HALO, theme::wash(halo, (halo.a() as f32 * focused) as u8)));
    }
    painter.rect_filled(rect, round, p.field);
    let rest = if error { p.danger } else { theme::mix(p.control_line, p.text_3, hot * 0.6) };
    let edge = if error { p.danger } else { theme::mix(rest, p.signal, focused) };
    painter.rect_stroke(rect.shrink(0.5), round, Stroke::new(tokens::LINE, edge));
}

pub struct Field<'a> {
    text: &'a mut String,
    hint: &'a str,
    width: Option<f32>,
    label: Option<&'a str>,
    error: Option<&'a str>,
    icon: Option<Icon>,
    chord: Option<&'a egui::KeyboardShortcut>,
    id: Option<egui::Id>,
}

impl<'a> Field<'a> {
    pub fn new(text: &'a mut String) -> Field<'a> {
        Field { text, hint: "", width: None, label: None, error: None, icon: None, chord: None, id: None }
    }

    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }

    pub fn width(mut self, width: impl Into<Option<f32>>) -> Self {
        self.width = width.into();
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn chord(mut self, chord: Option<&'a egui::KeyboardShortcut>) -> Self {
        self.chord = chord;
        self
    }

    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> Response {
        let p = pal();
        let id = self.id.unwrap_or_else(|| ui.next_auto_id().with("ncf-field"));
        let w = self.width.unwrap_or_else(|| ui.available_width());
        let mut out = None;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some(label) = self.label {
                let g = theme::type_galley(ui.ctx(), label, tokens::TYPE_LABEL, p.text_2);
                let (r, _) = ui.allocate_exact_size(Vec2::new(w, g.rect.height()), Sense::hover());
                ui.painter().galley(r.min, g, p.text_2);
                ui.add_space(FIELD_LABEL_GAP);
            }
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, tokens::LAYOUT_CONTROL_H), Sense::hover());
            let focused = ui.memory(|m| m.has_focus(id));
            let lit = anim::ease(ui.ctx(), id.with("lit"), focused, tokens::MOTION_QUICK);
            let hovered = ui.rect_contains_pointer(rect);
            let hot = anim::ease(ui.ctx(), id.with("hot"), hovered, tokens::MOTION_QUICK);
            field_frame(ui.painter(), rect, lit, hot, self.error.is_some());
            let left = if self.icon.is_some() { FIELD_ICON_PAD } else { FIELD_PAD };
            if let Some(icon) = self.icon {
                icons::draw(ui.painter(), Rect::from_center_size(Pos2::new(rect.left() + FIELD_PAD + 8.0, rect.center().y), Vec2::splat(16.0)), icon, p.text_3);
            }
            let mut right = FIELD_PAD;
            if let Some(c) = self.chord {
                let label = crate::keys::label(c);
                let size = crate::keys::cap_size(ui.ctx(), &label);
                let at = Rect::from_min_size(Pos2::new(rect.right() - 10.0 - size.x, rect.center().y - size.y * 0.5), size);
                crate::keys::cap_at(ui.painter(), at, &label);
                right = 10.0 + size.x + 8.0;
            }
            let inner = Rect::from_min_max(Pos2::new(rect.left() + left, rect.top()), Pos2::new(rect.right() - right, rect.bottom()));
            let edit = egui::TextEdit::singleline(self.text)
                .id(id)
                .frame(false)
                .margin(egui::Margin::ZERO)
                .font(theme::font_med(theme::T_BODY))
                .text_color(p.text)
                .vertical_align(Align::Center)
                .hint_text(egui::RichText::new(self.hint).color(p.text_3).font(theme::font_med(theme::T_BODY)))
                .desired_width(inner.width());
            let resp = ui.put(inner, edit);
            if let Some(err) = self.error {
                ui.add_space(FIELD_LABEL_GAP);
                let g = ui.painter().layout(err.to_string(), theme::font(theme::T_CAP), p.danger_hi, w);
                let (r, _) = ui.allocate_exact_size(Vec2::new(w, g.rect.height()), Sense::hover());
                ui.painter().galley(r.min, g, p.danger_hi);
            }
            out = Some(resp);
        });
        out.unwrap_or_else(|| ui.allocate_response(Vec2::ZERO, Sense::hover()))
    }
}

pub fn field(ui: &mut egui::Ui, text: &mut String, hint: &str, width: f32) -> Response {
    Field::new(text).hint(hint).width(width).show(ui)
}

pub fn search_field(ui: &mut egui::Ui, text: &mut String, hint: &str, chord: Option<&egui::KeyboardShortcut>, width: f32) -> Response {
    Field::new(text).hint(hint).width(width).icon(Icon::Search).chord(chord).show(ui)
}

pub const FIELD_GAP: f32 = 16.0;

pub fn grid_columns(width: f32, min: f32, gap: f32) -> usize {
    (((width + gap) / (min + gap)).floor() as usize).max(1)
}

pub fn field_grid(ui: &mut egui::Ui, count: usize, mut add: impl FnMut(&mut egui::Ui, usize)) {
    let w = ui.available_width();
    let n = grid_columns(w, tokens::LAYOUT_FIELD_COL, FIELD_GAP);
    let col = (w - FIELD_GAP * (n as f32 - 1.0)) / n as f32;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(FIELD_GAP, FIELD_GAP);
        for start in (0..count).step_by(n) {
            ui.horizontal_top(|ui| {
                for i in start..(start + n).min(count) {
                    ui.allocate_ui_with_layout(Vec2::new(col, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(col);
                        add(ui, i);
                    });
                }
            });
        }
    });
}

pub fn tabs(ui: &mut egui::Ui, labels: &[&str], current: usize) -> Option<usize> {
    let tabs: Vec<SegTab> = labels.iter().map(|l| SegTab::new(l)).collect();
    seg_tabs(ui, &tabs, current, None)
}

pub fn section(ui: &mut egui::Ui, label: &str) {
    let p = pal();
    ui.add_space(3.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), Sense::hover());
    eyebrow_text(ui.painter(), Pos2::new(rect.left(), rect.center().y), label, p.text_3);
    ui.add_space(4.0);
}

pub fn separator(ui: &mut egui::Ui) {
    let p = pal();
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 13.0), Sense::hover());
    let y = rect.center().y.round() + 0.5;
    ui.painter().line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
        Stroke::new(1.0_f32, p.line),
    );
}

// ribbon here---

pub fn ribbon_button(ui: &mut egui::Ui, icon: Icon, label: &str, tip_name: &str, on: bool) -> bool {
    let p = pal();
    let galley = if label.is_empty() {
        None
    } else {
        Some(ui.painter().layout_no_wrap(label.to_string(), theme::font_type(tokens::TYPE_MENU), Color32::PLACEHOLDER))
    };
    let h = tokens::LAYOUT_CONTROL_SM_H;
    let w = h + galley.as_ref().map(|g| g.rect.width() + 10.0).unwrap_or(0.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
    let lit = anim::ease(ui.ctx(), resp.id.with("on"), on, tokens::MOTION_QUICK);
    let (sel_fill, sel_ink) = p.selected();
    let r = egui::Rounding::same(theme::R_SM);
    let body = rect.translate(nudge(&resp));
    if lit > 0.005 {
        ui.painter().rect_filled(body, r, theme::wash(sel_fill, (255.0 * lit) as u8));
        ui.painter().rect_stroke(body.shrink(0.5), r, Stroke::new(tokens::LINE, theme::wash(p.line, (p.line.a() as f32 * lit) as u8)));
    } else if hot > 0.005 {
        ui.painter().rect_filled(body, r, theme::wash(p.hover_fill(), (255.0 * hot) as u8));
    }
    let ink = theme::mix(theme::mix(p.text_2, p.text, hot), sel_ink, lit);
    let glyph = Rect::from_center_size(Pos2::new(body.left() + h * 0.5, body.center().y), Vec2::splat(16.0));
    icons::draw(ui.painter(), glyph, icon, ink);
    if let Some(g) = galley {
        ui.painter().galley(Pos2::new(body.left() + h - 4.0, body.center().y - g.rect.height() * 0.5), g, ink);
    }
    focus(ui, &resp, rect, theme::R_SM);
    tip(resp, tip_name, None).clicked()
}

// segmented here---

pub const SEG_PAD: f32 = 3.0;
pub const SEG_GAP: f32 = 2.0;
pub const SEG_RADIUS: f32 = 9.0;

pub struct SegTab<'a> {
    pub label: &'a str,
    pub icon: Option<Icon>,
    pub count: Option<usize>,
}

impl<'a> SegTab<'a> {
    pub fn new(label: &'a str) -> SegTab<'a> {
        SegTab { label, icon: None, count: None }
    }
}

pub fn seg_height(size: Size) -> f32 {
    if size == Size::Sm {
        tokens::LAYOUT_CONTROL_SM_H - 4.0
    } else {
        tokens::LAYOUT_CONTROL_SM_H
    }
}

fn seg_badge_w(ctx: &egui::Context, n: usize) -> f32 {
    (theme::tracked_width(ctx, &n.min(99).to_string(), theme::font_bold(theme::T_MICRO), 0.0) + 10.0).max(18.0)
}

pub fn segmented(ui: &mut egui::Ui, options: &[(&str, Icon)], current: usize) -> Option<usize> {
    let tabs: Vec<SegTab> = options.iter().map(|(l, _)| SegTab::new(l)).collect();
    seg_tabs(ui, &tabs, current, None)
}

pub fn seg_tabs(ui: &mut egui::Ui, tabs: &[SegTab], current: usize, width: Option<f32>) -> Option<usize> {
    seg_tabs_sized(ui, tabs, current, width, Size::Md)
}

pub fn seg_tabs_sized(ui: &mut egui::Ui, tabs: &[SegTab], current: usize, width: Option<f32>, size: Size) -> Option<usize> {
    let p = pal();
    let font = theme::font_type(tokens::TYPE_BUTTON_SM);
    let pad_x = if size == Size::Sm { 11.0 } else { 14.0 };
    let seg_h = seg_height(size);
    let content: Vec<f32> = tabs
        .iter()
        .map(|t| {
            theme::tracked_width(ui.ctx(), t.label, font.clone(), 0.0)
                + if t.icon.is_some() { 22.0 } else { 0.0 }
                + t.count.map(|n| 6.0 + seg_badge_w(ui.ctx(), n)).unwrap_or(0.0)
        })
        .collect();
    let n = tabs.len().max(1) as f32;
    let chrome = SEG_PAD * 2.0 + SEG_GAP * (n - 1.0);
    let natural: Vec<f32> = content.iter().map(|c| c + pad_x * 2.0).collect();
    let fullest = content.iter().cloned().fold(0.0_f32, f32::max);
    let widths: Vec<f32> = match width {
        Some(total) => {
            let share = (total - chrome) / n;
            if share >= fullest + 16.0 {
                vec![share; tabs.len()]
            } else {
                let sum: f32 = content.iter().sum();
                let spare = ((total - chrome - sum) / n).max(16.0);
                content.iter().map(|c| c + spare).collect()
            }
        }
        None => natural,
    };
    let total = widths.iter().sum::<f32>() + chrome;
    let (rect, base) = ui.allocate_exact_size(Vec2::new(total, seg_h + SEG_PAD * 2.0), Sense::hover());
    let track = egui::Rounding::same(theme::R_MD);
    ui.painter().rect_filled(rect, track, p.sunken);
    ui.painter().rect_stroke(rect.shrink(0.5), track, Stroke::new(tokens::LINE, p.line));
    let mut x = rect.left() + SEG_PAD;
    let mut picked = None;
    for (i, t) in tabs.iter().enumerate() {
        let w = widths[i];
        let cell = Rect::from_min_size(Pos2::new(x, rect.top() + SEG_PAD), Vec2::new(w, seg_h));
        x += w + SEG_GAP;
        let resp = ui.interact(cell, base.id.with(("ncf-segtab", i)), Sense::click());
        let lit = anim::ease(ui.ctx(), resp.id.with("on"), i == current, tokens::MOTION_QUICK);
        let r = egui::Rounding::same(SEG_RADIUS);
        if lit > 0.005 {
            let mut on = ui.painter().clone();
            on.multiply_opacity(lit);
            theme::paint_shadow(&on, cell, SEG_RADIUS, p.shadows.seg);
            on.rect_filled(cell, r, p.seg_on);
            on.rect_stroke(cell.shrink(0.5), r, Stroke::new(tokens::LINE, p.line_strong));
        }
        let rest = if resp.hovered() { p.text } else { p.text_2 };
        let ink = theme::mix(rest, p.text, lit);
        let mut cx = cell.center().x - content[i] * 0.5;
        if let Some(icon) = t.icon {
            icons::draw(ui.painter(), Rect::from_center_size(Pos2::new(cx + 8.0, cell.center().y), Vec2::splat(16.0)), icon, ink);
            cx += 22.0;
        }
        let lw = theme::tracked_text(ui.painter(), Pos2::new(cx, cell.center().y), t.label, font.clone(), ink, 0.0);
        cx += lw + 6.0;
        if let Some(count) = t.count {
            let bw = seg_badge_w(ui.ctx(), count);
            let b = Rect::from_min_size(Pos2::new(cx, cell.center().y - 9.0), Vec2::new(bw, 18.0));
            ui.painter().rect_filled(b, egui::Rounding::same(9.0), p.signal);
            ui.painter().text(b.center(), egui::Align2::CENTER_CENTER, count.min(99).to_string(), theme::font_bold(theme::T_MICRO), p.ink);
        }
        focus(ui, &resp, cell, SEG_RADIUS);
        pointing(ui, &resp);
        if resp.clicked() {
            picked = Some(i);
        }
    }
    picked
}

pub fn pill_bar<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
    theme::glass_frame(theme::R_MD)
        .inner_margin(egui::Margin::symmetric(6.0, 4.0))
        .show(ui, |ui| ui.horizontal(|ui| add(ui)).inner)
}

// popups here---

pub const MENU_PAD: f32 = 6.0;
pub const MENU_GAP: f32 = 2.0;
pub const MENU_OFFSET: f32 = 6.0;

pub fn popover_frame() -> egui::Frame {
    let p = pal();
    egui::Frame::none()
        .fill(p.menu_bg)
        .stroke(Stroke::new(tokens::LINE, p.line_strong))
        .rounding(egui::Rounding::same(theme::R_MD))
        .shadow(theme::shadow_of(theme::Lift::Float))
        .inner_margin(egui::Margin::same(MENU_PAD))
}

pub fn menu_width(ui: &egui::Ui, labels: &[&str]) -> f32 {
    let widest = labels
        .iter()
        .map(|l| theme::tracked_width(ui.ctx(), l, theme::font_type(tokens::TYPE_MENU), 0.0))
        .fold(0.0_f32, f32::max);
    (widest + 64.0).clamp(tokens::LAYOUT_MENU_W - MENU_PAD * 2.0, 320.0)
}

pub struct MenuItem<'a> {
    label: &'a str,
    icon: Option<Icon>,
    chord: Option<&'a egui::KeyboardShortcut>,
    selected: bool,
    danger: bool,
    enabled: bool,
}

impl<'a> MenuItem<'a> {
    pub fn new(label: &'a str) -> MenuItem<'a> {
        MenuItem { label, icon: None, chord: None, selected: false, danger: false, enabled: true }
    }

    pub fn icon(mut self, icon: impl Into<Option<Icon>>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn chord(mut self, chord: Option<&'a egui::KeyboardShortcut>) -> Self {
        self.chord = chord;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(self, ui: &mut egui::Ui, rects: &mut Vec<Rect>) -> bool {
        let p = pal();
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(
            Vec2::new(w, tokens::LAYOUT_MENU_ITEM_H),
            if self.enabled { Sense::click() } else { Sense::hover() },
        );
        rects.push(rect);
        let hot = anim::ease(ui.ctx(), resp.id, resp.hovered() && self.enabled, tokens::MOTION_QUICK);
        let painter = faded(ui, self.enabled);
        let round = egui::Rounding::same(theme::R_XS);
        if self.selected {
            painter.rect_filled(rect, round, p.signal_soft);
        } else if hot > 0.01 {
            painter.rect_filled(rect, round, theme::wash(p.hover_fill(), (255.0 * hot) as u8));
        }
        let ink = if self.danger {
            p.danger_hi
        } else if self.selected {
            p.signal_hi
        } else {
            theme::mix(p.text_2, p.text, hot)
        };
        let mut x = rect.left() + 10.0;
        if let Some(icon) = self.icon {
            icons::draw(&painter, Rect::from_center_size(Pos2::new(x + 8.0, rect.center().y), Vec2::splat(16.0)), icon, ink);
            x += 26.0;
        }
        let mut room = rect.right() - 10.0 - x;
        if let Some(c) = self.chord {
            let label = crate::keys::label(c);
            let size = crate::keys::cap_size(ui.ctx(), &label);
            let at = Rect::from_min_size(Pos2::new(rect.right() - 10.0 - size.x, rect.center().y - size.y * 0.5), size);
            crate::keys::cap_at(&painter, at, &label);
            room -= size.x + 8.0;
        }
        let font = theme::font_type(tokens::TYPE_MENU);
        let shown = elide_to_width(ui.ctx(), self.label, font.clone(), 0.0, room);
        painter.text(Pos2::new(x, rect.center().y), egui::Align2::LEFT_CENTER, shown, font, ink);
        focus(ui, &resp, rect, theme::R_XS);
        self.enabled && resp.clicked()
    }
}

pub fn menu_item(
    ui: &mut egui::Ui,
    rects: &mut Vec<Rect>,
    label: &str,
    icon: Icon,
    critical: bool,
) -> bool {
    MenuItem::new(label).icon(icon).danger(critical).show(ui, rects)
}

pub fn menu_item_enabled(
    ui: &mut egui::Ui,
    rects: &mut Vec<Rect>,
    label: &str,
    icon: Icon,
    critical: bool,
    enabled: bool,
) -> bool {
    MenuItem::new(label).icon(icon).danger(critical).enabled(enabled).show(ui, rects)
}

pub fn menu_separator(ui: &mut egui::Ui) {
    let p = pal();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 9.0), Sense::hover());
    let y = rect.center().y.round() + 0.5;
    ui.painter().line_segment([Pos2::new(rect.left() + 6.0, y), Pos2::new(rect.right() - 6.0, y)], Stroke::new(tokens::LINE, p.line));
}

pub fn menu_logo_item(ui: &mut egui::Ui, rects: &mut Vec<Rect>) -> bool {
    let p = pal();
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, tokens::LAYOUT_MENU_ITEM_H), Sense::click());
    rects.push(rect);
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
    if hot > 0.01 {
        ui.painter().rect_filled(rect, egui::Rounding::same(theme::R_XS), theme::wash(p.hover_fill(), (255.0 * hot) as u8));
    }
    let color = theme::mix(p.text_2, p.text, hot);
    icons::draw(ui.painter(), Rect::from_center_size(Pos2::new(rect.left() + 18.0, rect.center().y), Vec2::splat(16.0)), Icon::External, color);
    crate::mark::logo(ui.painter(), Pos2::new(rect.left() + 36.0, rect.center().y), 13.0, color);
    focus(ui, &resp, rect, theme::R_XS);
    resp.clicked()
}

fn trigger_frame(ui: &egui::Ui, resp: &Response, rect: Rect, hot: f32) -> Rect {
    let p = pal();
    let body = rect.translate(nudge(resp));
    let round = egui::Rounding::same(theme::R_SM);
    ui.painter().rect_filled(body, round, theme::mix(p.deep, p.hover_fill(), hot));
    ui.painter().rect_stroke(body.shrink(0.5), round, Stroke::new(tokens::LINE, p.line_strong));
    body
}

pub fn dropdown(ui: &mut egui::Ui, icon: Icon, label: &str, open: bool, width: f32) -> Response {
    let p = pal();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, tokens::LAYOUT_CONTROL_SM_H), Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered() || open, tokens::MOTION_QUICK);
    let body = trigger_frame(ui, &resp, rect, hot);
    icons::draw(ui.painter(), Rect::from_center_size(Pos2::new(body.left() + 12.0 + 7.0, body.center().y), Vec2::splat(14.0)), icon, p.text_2);
    let font = theme::font_type(tokens::TYPE_MENU);
    let shown = elide_to_width(ui.ctx(), label, font.clone(), 0.0, width - 12.0 - 22.0 - 30.0);
    ui.painter().text(Pos2::new(body.left() + 34.0, body.center().y), egui::Align2::LEFT_CENTER, shown, font, p.text);
    let turn = anim::ease(ui.ctx(), resp.id.with("turn"), open, tokens::MOTION_QUICK);
    icons::draw(
        ui.painter(),
        Rect::from_center_size(Pos2::new(body.right() - 12.0 - 6.0, body.center().y), Vec2::splat(12.0)),
        if turn > 0.5 { Icon::ChevronUp } else { Icon::ChevronDown },
        p.text_2,
    );
    focus(ui, &resp, rect, theme::R_SM);
    pointing(ui, &resp);
    resp
}

pub fn select_button(ui: &mut egui::Ui, key: &str, value: &str) -> Response {
    let p = pal();
    let soft = theme::font_med(theme::T_SM);
    let strong = theme::font_semi(theme::T_SM);
    let kw = if key.is_empty() { 0.0 } else { theme::tracked_width(ui.ctx(), key, soft.clone(), 0.0) + 5.0 };
    let vw = theme::tracked_width(ui.ctx(), value, strong.clone(), 0.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(12.0 + kw + vw + 6.0 + 12.0 + 12.0, tokens::LAYOUT_CONTROL_SM_H), Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
    let body = trigger_frame(ui, &resp, rect, hot);
    if !key.is_empty() {
        theme::tracked_text(ui.painter(), Pos2::new(body.left() + 12.0, body.center().y), key, soft, p.text_3, 0.0);
    }
    theme::tracked_text(ui.painter(), Pos2::new(body.left() + 12.0 + kw, body.center().y), value, strong, p.text, 0.0);
    icons::draw(ui.painter(), Rect::from_center_size(Pos2::new(body.right() - 12.0 - 6.0, body.center().y), Vec2::splat(12.0)), Icon::ChevronDown, p.text_2);
    focus(ui, &resp, rect, theme::R_SM);
    pointing(ui, &resp);
    resp
}

pub fn select(ui: &mut egui::Ui, value: &str, width: f32) -> Response {
    let p = pal();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, tokens::LAYOUT_CONTROL_H), Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
    field_frame(ui.painter(), rect, 0.0, hot, false);
    let font = theme::font_med(theme::T_BODY);
    let shown = elide_to_width(ui.ctx(), value, font.clone(), 0.0, width - FIELD_PAD * 2.0 - 20.0);
    ui.painter().text(Pos2::new(rect.left() + FIELD_PAD, rect.center().y), egui::Align2::LEFT_CENTER, shown, font, p.text);
    icons::draw(ui.painter(), Rect::from_center_size(Pos2::new(rect.right() - FIELD_PAD - 6.0, rect.center().y), Vec2::splat(12.0)), Icon::ChevronDown, p.text_2);
    focus(ui, &resp, rect, theme::R_SM);
    pointing(ui, &resp);
    resp
}

pub struct Dismisser {
    pub opened_on: u64,
}

impl Dismisser {
    pub fn should_close(&self, ctx: &egui::Context, frame_no: u64, areas: &[Rect]) -> bool {
        if frame_no <= self.opened_on + 1 {
            return false;
        }
        if !ctx.input(|i| i.pointer.any_click()) {
            return false;
        }
        ctx.pointer_interact_pos()
            .map(|p| !areas.iter().any(|r| r.expand(4.0).contains(p)))
            .unwrap_or(false)
    }
}

pub fn elide(s: &str, max: usize) -> String {
    let max = max.max(4);
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let head: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{head}\u{2026}")
    }
}

pub fn elide_to_width(ctx: &egui::Context, text: &str, font: egui::FontId, tracking: f32, max_w: f32) -> String {
    let fits = |s: &str| theme::tracked_width(ctx, s, font.clone(), tracking) <= max_w;
    if fits(text) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let cut = |n: usize| -> String {
        let head: String = chars[..n].iter().collect();
        format!("{}\u{2026}", head.trim_end())
    };
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if fits(&cut(mid)) {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if lo == 0 && !fits("\u{2026}") {
        return String::new();
    }
    cut(lo)
}

fn text_width(ui: &egui::Ui, s: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(s.to_string(), theme::font_med(theme::T_MICRO), Color32::WHITE)
        .rect
        .width()
}

pub fn fit_text(ui: &egui::Ui, s: &str, room: f32) -> String {
    if room <= 20.0 {
        return String::new();
    }
    if text_width(ui, s) <= room {
        return s.to_string();
    }
    let mut words: Vec<&str> = s.split(' ').collect();
    while words.len() > 1 {
        words.pop();
        let candidate = format!("{}\u{2026}", words.join(" "));
        if text_width(ui, &candidate) <= room {
            return candidate;
        }
    }
    String::new()
}

pub fn pick_that_fits(ui: &egui::Ui, options: &[&str], room: f32) -> String {
    for o in options {
        if text_width(ui, o) <= room {
            return (*o).to_string();
        }
    }
    String::new()
}

pub fn swatch(
    ui: &mut egui::Ui,
    color: Color32,
    name: &str,
    selected: bool,
    id: Option<egui::Id>,
) -> bool {
    let (rect, resp) = match id {
        Some(id) => {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(19.0), Sense::hover());
            let resp = ui.interact(rect, id, Sense::click());
            (rect, resp)
        }
        None => ui.allocate_exact_size(Vec2::splat(19.0), Sense::click()),
    };
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), anim::HOVER);
    ui.painter().circle_filled(rect.center(), 6.0 + hot, color);
    if selected {
        ui.painter().circle_stroke(rect.center(), 8.5, Stroke::new(1.5_f32, pal().focus));
    }
    tip(resp, name, None).clicked()
}

// concept pieces here---

pub const TAG_H: f32 = 20.0;
pub const TAG_PAD: f32 = 7.0;
pub const TAG_RADIUS: f32 = 6.0;

pub fn tag_size(ctx: &egui::Context, text: &str) -> Vec2 {
    Vec2::new(theme::tracked_width(ctx, text, theme::font_type(tokens::TYPE_TAG), 0.0) + TAG_PAD * 2.0, TAG_H)
}

pub fn tag_at(painter: &egui::Painter, rect: Rect, text: &str, tone: Option<usize>) {
    let p = pal();
    let (ink, fill) = p.tag(tone);
    painter.rect_filled(rect, egui::Rounding::same(TAG_RADIUS), fill);
    theme::tracked_text(painter, Pos2::new(rect.left() + TAG_PAD, rect.center().y), text, theme::font_type(tokens::TYPE_TAG), ink, 0.0);
}

pub fn tag(ui: &mut egui::Ui, text: &str, tone: Option<usize>) -> Response {
    let (rect, resp) = ui.allocate_exact_size(tag_size(ui.ctx(), text), Sense::hover());
    tag_at(ui.painter(), rect, text, tone);
    resp
}

pub const SIDE_ROW_H: f32 = tokens::LAYOUT_NAV_H;

pub fn nav_fill(painter: &egui::Painter, rect: Rect, radius: f32, hot: f32, lit: f32) {
    let p = pal();
    let round = egui::Rounding::same(radius);
    if lit > 0.005 {
        painter.rect_filled(rect, round, theme::wash(p.nav_on, (p.nav_on.a() as f32 * lit) as u8));
        painter.rect_stroke(rect.shrink(0.5), round, Stroke::new(tokens::LINE, theme::wash(p.line, (p.line.a() as f32 * lit) as u8)));
    } else if hot > 0.005 {
        painter.rect_filled(rect, round, theme::wash(p.hover_fill(), (255.0 * hot) as u8));
    }
}

pub fn side_link(ui: &mut egui::Ui, icon: Icon, label: &str, trailing: Option<&str>, on: bool) -> Response {
    let p = pal();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), SIDE_ROW_H), Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
    let lit = anim::ease(ui.ctx(), resp.id.with("on"), on, tokens::MOTION_QUICK);
    nav_fill(ui.painter(), rect, theme::R_XS, hot, lit);
    let ink = theme::mix(theme::mix(p.text_2, p.text, hot), p.nav_on_text, lit);
    icons::draw(ui.painter(), Rect::from_center_size(Pos2::new(rect.left() + 10.0 + 9.0, rect.center().y), Vec2::splat(18.0)), icon, ink);
    let font = theme::font_med(theme::T_BODY);
    let room = rect.width() - 40.0 - if trailing.is_some() { 44.0 } else { 8.0 };
    ui.painter().text(Pos2::new(rect.left() + 40.0, rect.center().y), egui::Align2::LEFT_CENTER, elide_to_width(ui.ctx(), label, font.clone(), 0.0, room), font, ink);
    if let Some(t) = trailing {
        ui.painter().text(Pos2::new(rect.right() - 10.0, rect.center().y), egui::Align2::RIGHT_CENTER, t, theme::font_semi(theme::T_MICRO), p.text_3);
    }
    focus(ui, &resp, rect, theme::R_XS);
    pointing(ui, &resp);
    resp
}

pub fn side_section(ui: &mut egui::Ui, label: &str) {
    let p = pal();
    ui.add_space(12.0);
    let g = theme::type_galley(ui.ctx(), label, tokens::TYPE_GROUP, p.text_3);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), g.rect.height()), Sense::hover());
    ui.painter().galley(Pos2::new(rect.left() + 10.0, rect.top()), g, p.text_3);
    ui.add_space(4.0);
}

pub fn search_trigger(ui: &mut egui::Ui, width: f32, hint: &str, chord: &str) -> Response {
    let p = pal();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, tokens::LAYOUT_SEARCH_H), Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
    let round = egui::Rounding::same(theme::R_SM);
    ui.painter().rect_filled(rect, round, p.sunken);
    ui.painter().rect_stroke(rect.shrink(0.5), round, Stroke::new(tokens::LINE, theme::mix(p.line, p.line_strong, hot)));
    icons::draw(ui.painter(), Rect::from_center_size(Pos2::new(rect.left() + 12.0 + 8.0, rect.center().y), Vec2::splat(16.0)), Icon::Search, p.text_3);
    let mut room = rect.width() - 38.0 - 12.0;
    if !chord.is_empty() {
        let size = crate::keys::cap_size(ui.ctx(), chord);
        let at = Rect::from_min_size(Pos2::new(rect.right() - 10.0 - size.x, rect.center().y - size.y * 0.5), size);
        crate::keys::cap_at(ui.painter(), at, chord);
        room -= size.x + 10.0;
    }
    let font = theme::font(theme::T_SM);
    ui.painter().text(Pos2::new(rect.left() + 38.0, rect.center().y), egui::Align2::LEFT_CENTER, elide_to_width(ui.ctx(), hint, font.clone(), 0.0, room), font, p.text_3);
    focus(ui, &resp, rect, theme::R_SM);
    pointing(ui, &resp);
    resp
}

pub const CHIP_ICON: f32 = 46.0;

pub fn icon_chip(painter: &egui::Painter, centre: Pos2, side: f32, icon: Icon, fill: Color32, ink: Color32) {
    let rect = Rect::from_center_size(centre, Vec2::splat(side));
    painter.rect_filled(rect, egui::Rounding::same(14.0), fill);
    icons::draw(painter, Rect::from_center_size(centre, Vec2::splat(20.0)), icon, ink);
}

pub fn empty_state(ui: &mut egui::Ui, icon: Icon, title: &str, body: &str, action: Option<&str>) -> bool {
    let p = pal();
    let w = ui.available_width();
    let wrap = (w - 48.0).min(440.0);
    let title_g = ui.painter().layout(title.to_string(), theme::font_type(tokens::TYPE_HEADING), p.text, w - 48.0);
    let body_g = ui.painter().layout(body.to_string(), theme::font(theme::T_SM), p.text_2, wrap);
    let btn = action.map(|a| Btn::primary(a).size(Size::Sm));
    let btn_h = if btn.is_some() { 16.0 + Size::Sm.height() } else { 0.0 };
    let h = 34.0 + CHIP_ICON + 14.0 + title_g.rect.height() + 6.0 + body_g.rect.height() + btn_h + 34.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    theme::surface(ui.painter(), rect, theme::R_LG, theme::Lift::Flat);
    theme::mesh(ui.painter(), rect.shrink(1.0), theme::R_LG - 1.0, theme::MeshKind::Empty);
    let mut y = rect.top() + 34.0;
    icon_chip(ui.painter(), Pos2::new(rect.center().x, y + CHIP_ICON * 0.5), CHIP_ICON, icon, p.signal_soft, p.signal_hi);
    y += CHIP_ICON + 14.0;
    let th = title_g.rect.height();
    ui.painter().galley(Pos2::new(rect.center().x - title_g.rect.width() * 0.5, y), title_g, p.text);
    y += th + 6.0;
    let bh = body_g.rect.height();
    ui.painter().galley(Pos2::new(rect.center().x - body_g.rect.width() * 0.5, y), body_g, p.text_2);
    y += bh + 16.0;
    let mut clicked = false;
    if let Some(b) = btn {
        let bw = b.natural_width(ui.ctx());
        let at = Rect::from_min_size(Pos2::new(rect.center().x - bw * 0.5, y), Vec2::new(bw, Size::Sm.height()));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(at).layout(Layout::left_to_right(Align::Center)));
        clicked = b.id(ui.id().with(("ncf-empty", title))).show(&mut child).clicked();
    }
    clicked
}


// shell parts here---

pub const SIDE_PRIMARY_GAP: f32 = 10.0;
pub const STATUS_TEXT: f32 = 12.5;
pub const STATUS_GAP: f32 = 18.0;

pub fn side_primary(ui: &mut egui::Ui, label: &str, icon: Icon) -> Response {
    let w = ui.available_width();
    let resp = Btn::primary(label).icon(icon).width(w).show(ui);
    ui.add_space(SIDE_PRIMARY_GAP);
    resp
}

pub fn status_text(ui: &mut egui::Ui, text: &str) -> Response {
    ui.label(egui::RichText::new(text).font(theme::font(STATUS_TEXT)).color(pal().text_2))
}
