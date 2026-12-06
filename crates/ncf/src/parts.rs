use eframe::egui::{self, Align, Color32, Layout, Pos2, Rect, Response, Sense, Stroke, Vec2};

use crate::anim;
use crate::icons::{self, Icon};
use crate::theme::{self, pal};
use crate::tokens;
use crate::ui::{chip_colors, elide_to_width, focus, icon_button, pointing, tag_at, tag_size, Chip, CHIP_H, CHIP_PAD};

// avatars here---

pub fn avatar(painter: &egui::Painter, rect: Rect, initials: &str, i: usize) {
    let p = pal();
    let r = rect.width().min(rect.height()) * 0.5;
    painter.circle_filled(rect.center(), r, p.avatar(i));
    let size = (r * 0.8).round().max(9.0);
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, initials, theme::font_bold(size), Color32::WHITE);
}

pub const AVATAR: f32 = 30.0;

// rows here---

#[derive(Clone, Copy, Debug)]
pub enum Lead<'a> {
    None,
    Cover(&'a str),
    Number(usize),
    Avatar(&'a str, usize),
    Icon(Icon),
}

#[derive(Clone, Copy, Debug)]
pub enum Trailing<'a> {
    None,
    Chip(&'a str, Chip),
    Tag(&'a str, Option<usize>),
    Text(&'a str),
}

pub const ROW_PAD: f32 = tokens::LAYOUT_ROW_PAD;
pub const ROW_GAP: f32 = 12.0;
pub const COVER: Vec2 = Vec2::new(40.0, 52.0);
pub const NUMBER: f32 = 28.0;

pub struct Row<'a> {
    title: &'a str,
    caption: &'a str,
    lead: Lead<'a>,
    trailing: Trailing<'a>,
    selected: bool,
}

impl<'a> Row<'a> {
    pub fn new(title: &'a str) -> Row<'a> {
        Row { title, caption: "", lead: Lead::None, trailing: Trailing::None, selected: false }
    }

    pub fn caption(mut self, caption: &'a str) -> Self {
        self.caption = caption;
        self
    }

    pub fn lead(mut self, lead: Lead<'a>) -> Self {
        self.lead = lead;
        self
    }

    pub fn trailing(mut self, trailing: Trailing<'a>) -> Self {
        self.trailing = trailing;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn lead_size(&self) -> Vec2 {
        match self.lead {
            Lead::None => Vec2::ZERO,
            Lead::Cover(_) => COVER,
            Lead::Number(_) => Vec2::splat(NUMBER),
            Lead::Avatar(..) => Vec2::splat(AVATAR),
            Lead::Icon(_) => Vec2::splat(32.0),
        }
    }

    pub fn show(self, ui: &mut egui::Ui) -> Response {
        let p = pal();
        let w = ui.available_width();
        let lead = self.lead_size();
        let text_h = 18.0 + if self.caption.is_empty() { 0.0 } else { 17.0 };
        let h = lead.y.max(text_h) + ROW_PAD * 2.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
        let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
        let lit = anim::ease(ui.ctx(), resp.id.with("on"), self.selected, tokens::MOTION_QUICK);
        crate::ui::nav_fill(ui.painter(), rect, theme::R_MD, hot, lit);
        let painter = ui.painter();
        let mut x = rect.left() + ROW_PAD;
        let cy = rect.center().y;
        if lead.x > 0.0 {
            let at = Rect::from_min_size(Pos2::new(x, cy - lead.y * 0.5), lead);
            match self.lead {
                Lead::Cover(id) => theme::mesh(painter, at, theme::R_XS, theme::cover_for(id)),
                Lead::Number(n) => {
                    let label = format!("{n:02}");
                    let font = theme::font_bold(theme::T_CAP);
                    if self.selected {
                        theme::marker(painter, at);
                        painter.text(at.center(), egui::Align2::CENTER_CENTER, label, font, Color32::WHITE);
                    } else {
                        painter.rect_filled(at, egui::Rounding::same(7.0), p.sunken);
                        painter.text(at.center(), egui::Align2::CENTER_CENTER, label, font, p.text_2);
                    }
                }
                Lead::Avatar(initials, i) => avatar(painter, at, initials, i),
                Lead::Icon(icon) => {
                    painter.rect_filled(at, egui::Rounding::same(theme::R_XS), p.sunken);
                    icons::draw(painter, Rect::from_center_size(at.center(), Vec2::splat(18.0)), icon, p.text_2);
                }
                Lead::None => {}
            }
            x += lead.x + ROW_GAP;
        }
        let mut right = rect.right() - ROW_PAD;
        match self.trailing {
            Trailing::None => {}
            Trailing::Chip(text, kind) => {
                let size = crate::ui::chip_size(ui.ctx(), text);
                let at = Rect::from_min_size(Pos2::new(right - size.x, cy - CHIP_H * 0.5), size);
                let (fill, edge, ink) = chip_colors(kind, 0.0);
                painter.rect_filled(at, egui::Rounding::same(CHIP_H * 0.5), fill);
                if edge.a() > 0 {
                    painter.rect_stroke(at.shrink(0.5), egui::Rounding::same(CHIP_H * 0.5), Stroke::new(tokens::LINE, edge));
                }
                theme::tracked_text(painter, Pos2::new(at.left() + CHIP_PAD, cy), text, theme::font_type(tokens::TYPE_CHIP), ink, 0.0);
                right = at.left() - ROW_GAP;
            }
            Trailing::Tag(text, tone) => {
                let size = tag_size(ui.ctx(), text);
                let at = Rect::from_min_size(Pos2::new(right - size.x, cy - size.y * 0.5), size);
                tag_at(painter, at, text, tone);
                right = at.left() - ROW_GAP;
            }
            Trailing::Text(text) => {
                let font = theme::font(theme::T_CAP);
                let tw = theme::tracked_width(ui.ctx(), text, font.clone(), 0.0);
                painter.text(Pos2::new(right, cy), egui::Align2::RIGHT_CENTER, text, font, p.text_3);
                right -= tw + ROW_GAP;
            }
        }
        let room = (right - x).max(0.0);
        let title_font = theme::font_semi(theme::T_BODY);
        let title = elide_to_width(ui.ctx(), self.title, title_font.clone(), 0.0, room);
        if self.caption.is_empty() {
            painter.text(Pos2::new(x, cy), egui::Align2::LEFT_CENTER, title, title_font, p.text);
        } else {
            let top = cy - text_h * 0.5;
            painter.text(Pos2::new(x, top + 9.0), egui::Align2::LEFT_CENTER, title, title_font, p.text);
            let cap_font = theme::font(theme::T_CAP);
            let caption = elide_to_width(ui.ctx(), self.caption, cap_font.clone(), 0.0, room);
            painter.text(Pos2::new(x, top + 18.0 + 8.5), egui::Align2::LEFT_CENTER, caption, cap_font, p.text_3);
        }
        focus(ui, &resp, rect, theme::R_MD);
        pointing(ui, &resp);
        resp
    }
}

// tiles here---

pub fn tile_frame() -> egui::Frame {
    let p = pal();
    egui::Frame::none()
        .fill(p.deep)
        .stroke(Stroke::new(tokens::LINE, p.line))
        .rounding(egui::Rounding::same(theme::R_LG))
        .inner_margin(egui::Margin::same(tokens::LAYOUT_TILE_PAD))
}

pub fn tile<R>(ui: &mut egui::Ui, clickable: bool, add: impl FnOnce(&mut egui::Ui) -> R) -> (R, Response) {
    let p = pal();
    let id = ui.next_auto_id().with("ncf-tile");
    let before: Option<Rect> = ui.ctx().data(|d| d.get_temp(id));
    let sense = if clickable { Sense::click() } else { Sense::hover() };
    let early = before.map(|r| ui.interact(r, id, sense));
    let mut prepared = tile_frame().begin(ui);
    prepared.content_ui.spacing_mut().item_spacing.y = tokens::LAYOUT_TILE_GAP;
    let inner = prepared.content_ui.vertical(add).inner;
    let hot = early.as_ref().map(|r| clickable && r.hovered()).unwrap_or(false);
    let t = anim::ease(ui.ctx(), id.with("hot"), hot, tokens::MOTION_QUICK);
    prepared.frame.stroke = Stroke::new(tokens::LINE, theme::mix(p.line, p.line_strong, t));
    let outer = prepared.end(ui);
    ui.ctx().data_mut(|d| d.insert_temp(id, outer.rect));
    let resp = early.unwrap_or(outer);
    if clickable {
        focus(ui, &resp, resp.rect, theme::R_LG);
        pointing(ui, &resp);
    }
    (inner, resp)
}

pub fn tile_header(ui: &mut egui::Ui, title: &str, action: Option<&str>) -> bool {
    let p = pal();
    let mut clicked = false;
    ui.horizontal(|ui| {
        let g = theme::type_galley(ui.ctx(), title, tokens::TYPE_HEADING, p.text);
        let (r, _) = ui.allocate_exact_size(Vec2::new(g.rect.width(), crate::ui::Size::Sm.height()), Sense::hover());
        ui.painter().galley(Pos2::new(r.left(), r.center().y - g.rect.height() * 0.5), g, p.text);
        if let Some(a) = action {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                clicked = crate::ui::Btn::ghost(a).size(crate::ui::Size::Sm).show(ui).clicked();
            });
        }
    });
    clicked
}

pub fn link_arrow(ui: &mut egui::Ui, text: &str) -> bool {
    let p = pal();
    let label = format!("{text} →");
    let font = theme::font_semi(theme::T_SM);
    let w = theme::tracked_width(ui.ctx(), &label, font.clone(), 0.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
    let ink = theme::mix(p.signal_hi, p.text, hot);
    theme::tracked_text(ui.painter(), Pos2::new(rect.left(), rect.center().y), &label, font, ink, 0.0);
    if resp.hovered() {
        let y = rect.bottom() - 1.5;
        ui.painter().line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(tokens::LINE, ink));
    }
    focus(ui, &resp, rect, 4.0);
    pointing(ui, &resp);
    resp.clicked()
}

// board here---

pub const LANE_PAD: f32 = 8.0;
pub const LANE_GAP: f32 = 10.0;
pub const LANE_BAR: Vec2 = Vec2::new(3.0, 14.0);

pub fn lane<R>(ui: &mut egui::Ui, name: &str, group: usize, count: Option<usize>, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.vertical(|ui| lane_body(ui, name, group, count, add)).inner
}

fn lane_body<R>(ui: &mut egui::Ui, name: &str, group: usize, count: Option<usize>, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let p = pal();
    let w = ui.available_width();
    let (head, _) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::hover());
    let bar = Rect::from_min_size(Pos2::new(head.left() + 4.0, head.center().y - LANE_BAR.y * 0.5), LANE_BAR);
    ui.painter().rect_filled(bar, egui::Rounding::same(LANE_BAR.x * 0.5), p.group(group));
    let g = theme::type_galley(ui.ctx(), name, tokens::TYPE_LANE, p.text);
    ui.painter().galley(Pos2::new(bar.right() + 8.0, head.center().y - g.rect.height() * 0.5), g, p.text);
    if let Some(n) = count {
        ui.painter().text(Pos2::new(head.right() - 4.0, head.center().y), egui::Align2::RIGHT_CENTER, n.to_string(), theme::font_semi(theme::T_SM), p.text_3);
    }
    ui.add_space(8.0);
    egui::Frame::none()
        .fill(p.lane_bg)
        .rounding(egui::Rounding::same(theme::R_LG))
        .inner_margin(egui::Margin::same(LANE_PAD))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = LANE_GAP;
            add(ui)
        })
        .inner
}

pub struct Card<'a> {
    pub number: Option<&'a str>,
    pub title: &'a str,
    pub line: &'a str,
    pub tag: Option<(&'a str, Option<usize>)>,
    pub dragging: bool,
}

impl<'a> Card<'a> {
    pub fn new(title: &'a str) -> Card<'a> {
        Card { number: None, title, line: "", tag: None, dragging: false }
    }

    pub fn show(self, ui: &mut egui::Ui) -> Response {
        let p = pal();
        let w = ui.available_width();
        let pad = 14.0;
        let room = w - pad * 2.0;
        let title = ui.painter().layout(self.title.to_string(), theme::font_bold(theme::T_BODY), p.text, room);
        let line = (!self.line.is_empty()).then(|| ui.painter().layout(self.line.to_string(), theme::font(theme::T_SM), p.text_2, room));
        let mut h = pad * 2.0 + title.rect.height();
        if self.number.is_some() {
            h += 14.0 + 4.0;
        }
        if let Some(l) = &line {
            h += 4.0 + l.rect.height();
        }
        if self.tag.is_some() {
            h += 10.0 + crate::ui::TAG_H;
        }
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click_and_drag());
        let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
        let mut painter = ui.painter().clone();
        if self.dragging {
            painter.multiply_opacity(0.5);
        }
        let round = egui::Rounding::same(theme::R_MD);
        painter.rect_filled(rect, round, p.deep);
        painter.rect_stroke(rect.shrink(0.5), round, Stroke::new(tokens::LINE, theme::mix(p.line, p.line_strong, hot)));
        let left = rect.left() + pad;
        let mut y = rect.top() + pad;
        if let Some(n) = self.number {
            painter.text(Pos2::new(left, y + 7.0), egui::Align2::LEFT_CENTER, n, theme::font_bold(theme::T_MICRO), p.text_3);
            y += 14.0 + 4.0;
        }
        let th = title.rect.height();
        painter.galley(Pos2::new(left, y), title, p.text);
        y += th;
        if let Some(l) = line {
            y += 4.0;
            let lh = l.rect.height();
            painter.galley(Pos2::new(left, y), l, p.text_2);
            y += lh;
        }
        if let Some((text, tone)) = self.tag {
            y += 10.0;
            let size = tag_size(ui.ctx(), text);
            tag_at(&painter, Rect::from_min_size(Pos2::new(left, y), size), text, tone);
        }
        focus(ui, &resp, rect, theme::R_MD);
        if resp.hovered() && !self.dragging {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        resp
    }
}

// notes here---

pub struct Note<'a> {
    pub initials: &'a str,
    pub avatar: usize,
    pub name: &'a str,
    pub text: &'a str,
    pub when: &'a str,
}

impl Note<'_> {
    pub fn show(self, ui: &mut egui::Ui) -> Response {
        let p = pal();
        let w = ui.available_width();
        let pad = 12.0;
        let gap = 10.0;
        let room = w - pad * 2.0 - AVATAR - gap;
        let text = ui.painter().layout(self.text.to_string(), theme::font(theme::T_SM), p.text_2, room);
        let h = pad * 2.0 + (18.0 + 2.0 + text.rect.height() + if self.when.is_empty() { 0.0 } else { 18.0 }).max(AVATAR);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        let round = egui::Rounding::same(theme::R_MD);
        ui.painter().rect_filled(rect, round, p.panel_2);
        ui.painter().rect_stroke(rect.shrink(0.5), round, Stroke::new(tokens::LINE, p.line));
        avatar(ui.painter(), Rect::from_min_size(rect.min + Vec2::splat(pad), Vec2::splat(AVATAR)), self.initials, self.avatar);
        let left = rect.left() + pad + AVATAR + gap;
        let mut y = rect.top() + pad;
        ui.painter().text(Pos2::new(left, y + 9.0), egui::Align2::LEFT_CENTER, self.name, theme::font_bold(theme::T_SM), p.text);
        y += 20.0;
        let th = text.rect.height();
        ui.painter().galley(Pos2::new(left, y), text, p.text_2);
        y += th;
        if !self.when.is_empty() {
            ui.painter().text(Pos2::new(left, y + 10.0), egui::Align2::LEFT_CENTER, self.when, theme::font(theme::T_CAP), p.text_3);
        }
        resp
    }
}

// dialogs here---

pub struct Dialog<'a> {
    pub title: &'a str,
    pub small: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogOut {
    Open,
    Close,
}

pub const DIALOG_HEAD: Vec2 = Vec2::new(18.0, 16.0);
pub const DIALOG_FOOT: Vec2 = Vec2::new(18.0, 14.0);
pub const DIALOG_GAP: f32 = 10.0;

fn rule_across(ui: &mut egui::Ui) {
    let p = pal();
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment([Pos2::new(r.left(), r.center().y), Pos2::new(r.right(), r.center().y)], Stroke::new(tokens::LINE, p.line));
}

pub fn dialog(
    ctx: &egui::Context,
    id: &str,
    d: &Dialog,
    body: impl FnOnce(&mut egui::Ui),
    footer: impl FnOnce(&mut egui::Ui),
) -> DialogOut {
    let p = pal();
    let mut out = DialogOut::Open;
    let t = anim::ease(ctx, (id, "ncf-dialog"), true, tokens::MOTION_QUICK);
    if crate::ui::scrim(ctx, &format!("{id}-scrim"), t) {
        out = DialogOut::Close;
    }
    let width = if d.small { tokens::LAYOUT_DIALOG_SM_W } else { tokens::LAYOUT_DIALOG_W };
    let width = width.min(ctx.screen_rect().width() - 32.0);
    egui::Area::new(egui::Id::new(id))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .movable(false)
        .show(ctx, |ui| {
            ui.multiply_opacity(t);
            egui::Frame::none()
                .fill(p.menu_bg)
                .stroke(Stroke::new(tokens::LINE, p.line_strong))
                .rounding(egui::Rounding::same(theme::R_XL))
                .shadow(theme::shadow_of(theme::Lift::Lift))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    egui::Frame::none().inner_margin(egui::Margin::symmetric(DIALOG_HEAD.x, DIALOG_HEAD.y)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let g = theme::type_galley(ui.ctx(), d.title, tokens::TYPE_DIALOG, p.text);
                            let (r, _) = ui.allocate_exact_size(Vec2::new(g.rect.width(), crate::ui::ICON_BUTTON_SM), Sense::hover());
                            ui.painter().galley(Pos2::new(r.left(), r.center().y - g.rect.height() * 0.5), g, p.text);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_button(ui, Icon::Close, "Close · Esc", crate::ui::ICON_BUTTON_SM) {
                                    out = DialogOut::Close;
                                }
                            });
                        });
                    });
                    rule_across(ui);
                    egui::Frame::none().inner_margin(egui::Margin::same(tokens::LAYOUT_DIALOG_PAD)).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;
                        body(ui);
                    });
                    rule_across(ui);
                    egui::Frame::none().inner_margin(egui::Margin::symmetric(DIALOG_FOOT.x, DIALOG_FOOT.y)).show(ui, |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = DIALOG_GAP;
                            footer(ui);
                        });
                    });
                });
        });
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        out = DialogOut::Close;
    }
    out
}

// update box here---

pub fn update_box(ui: &mut egui::Ui, title: &str, detail: &str, fraction: Option<f32>) -> Response {
    let p = pal();
    let w = ui.available_width();
    let pad = 14.0;
    let h = pad * 2.0 + 18.0 + if fraction.is_some() { 10.0 + 6.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let round = egui::Rounding::same(theme::R_MD);
    ui.painter().rect_filled(rect, round, p.panel_2);
    ui.painter().rect_stroke(rect.shrink(0.5), round, Stroke::new(tokens::LINE, p.line));
    let y = rect.top() + pad + 9.0;
    let detail_font = theme::font(theme::T_CAP);
    let dw = theme::tracked_width(ui.ctx(), detail, detail_font.clone(), 0.0);
    ui.painter().text(Pos2::new(rect.right() - pad, y), egui::Align2::RIGHT_CENTER, detail, detail_font, p.text_2);
    let title_font = theme::font_semi(theme::T_SM);
    let shown = elide_to_width(ui.ctx(), title, title_font.clone(), 0.0, w - pad * 2.0 - dw - 12.0);
    ui.painter().text(Pos2::new(rect.left() + pad, y), egui::Align2::LEFT_CENTER, shown, title_font, p.text);
    if let Some(f) = fraction {
        let bar = Rect::from_min_size(Pos2::new(rect.left() + pad, rect.bottom() - pad - 6.0), Vec2::new(w - pad * 2.0, 6.0));
        theme::gradient_bar(ui.painter(), bar, f.clamp(0.0, 1.0));
    }
    resp
}

// palette here---

#[derive(Clone, Debug, PartialEq)]
pub struct PaletteItem {
    pub group: String,
    pub label: String,
    pub action: String,
    pub chord: Option<egui::KeyboardShortcut>,
}

impl PaletteItem {
    pub fn new(group: &str, label: &str, action: &str) -> PaletteItem {
        PaletteItem { group: group.into(), label: label.into(), action: action.into(), chord: None }
    }

    pub fn chord(mut self, chord: Option<egui::KeyboardShortcut>) -> Self {
        self.chord = chord;
        self
    }
}

#[derive(Clone, Debug, Default)]
pub struct PaletteState {
    pub open: bool,
    pub query: String,
    pub selected: usize,
    last_query: String,
    follow: bool,
}

impl PaletteState {
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.last_query.clear();
        self.selected = 0;
        self.follow = true;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn toggle(&mut self) {
        if self.open {
            self.close();
        } else {
            self.open();
        }
    }
}

pub const PALETTE_ITEM_H: f32 = 42.0;
pub const PALETTE_LIST_MAX: f32 = 330.0;
pub const PALETTE_GROUP_W: f32 = 70.0;
pub const PALETTE_TOP: f32 = 0.18;
pub const PALETTE_HINT: &str = "Search or run a command";
pub const PALETTE_NONE: &str = "Nothing matches. Try another word.";

pub fn palette_filter(items: &[PaletteItem], query: &str) -> Vec<usize> {
    let words: Vec<String> = query.split_whitespace().map(|w| w.to_lowercase()).collect();
    if words.is_empty() {
        return (0..items.len()).collect();
    }
    let whole = words.join(" ");
    let mut hits: Vec<(u8, usize)> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let label = item.label.to_lowercase();
        let hay = format!("{} {}", item.group.to_lowercase(), label);
        if !words.iter().all(|w| hay.contains(w.as_str())) {
            continue;
        }
        let starts = |w: &str| hay.split_whitespace().any(|h| h.starts_with(w));
        let rank = if label.starts_with(&whole) {
            0
        } else if words.iter().all(|w| starts(w)) {
            1
        } else {
            2
        };
        hits.push((rank, i));
    }
    hits.sort_by_key(|h| h.0);
    hits.into_iter().map(|h| h.1).collect()
}

pub fn palette(ctx: &egui::Context, state: &mut PaletteState, items: &[PaletteItem]) -> Option<String> {
    if !state.open {
        return None;
    }
    let p = pal();
    let t = anim::ease(ctx, "ncf-palette", true, tokens::MOTION_QUICK);
    let (up, down, enter, esc) = ctx.input_mut(|i| {
        (
            i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
            i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
        )
    });
    if crate::ui::scrim(ctx, "ncf-palette-scrim", t) || esc {
        state.close();
        return None;
    }
    let screen = ctx.screen_rect();
    let width = tokens::LAYOUT_PALETTE_W.min(screen.width() - 32.0);
    let at = Pos2::new(screen.center().x - width * 0.5, screen.top() + screen.height() * PALETTE_TOP);
    let mut chosen: Option<String> = None;
    egui::Area::new(egui::Id::new("ncf-palette"))
        .order(egui::Order::Foreground)
        .fixed_pos(at)
        .movable(false)
        .show(ctx, |ui| {
            ui.multiply_opacity(t);
            egui::Frame::none()
                .fill(p.menu_bg)
                .stroke(Stroke::new(tokens::LINE, p.line_strong))
                .rounding(egui::Rounding::same(theme::R_XL))
                .shadow(theme::shadow_of(theme::Lift::Lift))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    egui::Frame::none().inner_margin(egui::Margin::symmetric(16.0, 14.0)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                            icons::draw(ui.painter(), r, Icon::Search, p.text_3);
                            let esc_w = crate::keys::cap_size(ui.ctx(), "Esc").x;
                            let room = (ui.available_width() - esc_w - 10.0).max(40.0);
                            let edit = egui::TextEdit::singleline(&mut state.query)
                                .id(egui::Id::new("ncf-palette-input"))
                                .frame(false)
                                .margin(Vec2::ZERO)
                                .font(theme::font_med(16.0))
                                .text_color(p.text)
                                .hint_text(egui::RichText::new(PALETTE_HINT).font(theme::font_med(16.0)).color(p.text_3))
                                .desired_width(room)
                                .lock_focus(true);
                            let resp = ui.add(edit);
                            if !resp.has_focus() {
                                resp.request_focus();
                            }
                            crate::keys::cap_text(ui, "Esc");
                        });
                    });
                    rule_across(ui);
                    if state.query != state.last_query {
                        state.last_query = state.query.clone();
                        state.selected = 0;
                        state.follow = true;
                    }
                    let hits = palette_filter(items, &state.query);
                    if !hits.is_empty() {
                        if down {
                            state.selected = (state.selected + 1) % hits.len();
                            state.follow = true;
                        }
                        if up {
                            state.selected = (state.selected + hits.len() - 1) % hits.len();
                            state.follow = true;
                        }
                        state.selected = state.selected.min(hits.len() - 1);
                        if enter {
                            chosen = Some(items[hits[state.selected]].action.clone());
                        }
                    }
                    egui::Frame::none().inner_margin(egui::Margin::same(8.0)).show(ui, |ui| {
                        if hits.is_empty() {
                            egui::Frame::none().inner_margin(egui::Margin::same(10.0)).show(ui, |ui| {
                                ui.label(egui::RichText::new(PALETTE_NONE).font(theme::font(theme::T_BODY)).color(p.text_2));
                            });
                            return;
                        }
                        egui::ScrollArea::vertical().id_salt("ncf-palette-list").max_height(PALETTE_LIST_MAX).auto_shrink([false, true]).show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            for (k, &i) in hits.iter().enumerate() {
                                let item = &items[i];
                                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), PALETTE_ITEM_H), Sense::click());
                                if resp.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
                                    state.selected = k;
                                }
                                let on = k == state.selected;
                                if on {
                                    ui.painter().rect_filled(rect, egui::Rounding::same(theme::R_XS), p.signal_soft);
                                    if state.follow {
                                        ui.scroll_to_rect(rect, None);
                                    }
                                }
                                let ink = if on { p.signal_hi } else { p.text };
                                let mid = rect.center().y;
                                let gf = theme::font(theme::T_CAP);
                                let group = elide_to_width(ui.ctx(), &item.group, gf.clone(), 0.0, PALETTE_GROUP_W - 8.0);
                                ui.painter().text(Pos2::new(rect.left() + 12.0, mid), egui::Align2::LEFT_CENTER, group, gf, p.text_3);
                                let mut right = rect.right() - 12.0;
                                if let Some(c) = &item.chord {
                                    let text = crate::keys::label(c);
                                    let size = crate::keys::cap_size(ui.ctx(), &text);
                                    crate::keys::cap_at(ui.painter(), Rect::from_min_size(Pos2::new(right - size.x, mid - size.y * 0.5), size), &text);
                                    right -= size.x + 10.0;
                                }
                                let lx = rect.left() + 12.0 + PALETTE_GROUP_W;
                                let lf = theme::font_med(theme::T_BODY);
                                let label = elide_to_width(ui.ctx(), &item.label, lf.clone(), 0.0, (right - lx).max(20.0));
                                ui.painter().text(Pos2::new(lx, mid), egui::Align2::LEFT_CENTER, label, lf, ink);
                                pointing(ui, &resp);
                                if resp.clicked() {
                                    chosen = Some(item.action.clone());
                                }
                            }
                        });
                        state.follow = false;
                    });
                    rule_across(ui);
                    egui::Frame::none().inner_margin(egui::Margin::symmetric(16.0, 10.0)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (keys, what) in [(&["↑", "↓"][..], "Move"), (&["Enter"][..], "Open"), (&["Esc"][..], "Close")] {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                for k in keys {
                                    crate::keys::cap_text(ui, k);
                                }
                                ui.label(egui::RichText::new(what).font(theme::font(theme::T_CAP)).color(p.text_3));
                                ui.add_space(12.0);
                            }
                        });
                    });
                });
        });
    if chosen.is_some() {
        state.close();
    }
    chosen
}
