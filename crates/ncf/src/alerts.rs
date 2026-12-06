#![allow(dead_code)]

use web_time::{Duration, Instant};

use eframe::egui::{self, Align, Color32, Layout, Pos2, Rect, Sense, Stroke, Vec2};

use crate::anim;
use crate::icons::{self, Icon};
use crate::ui::{Btn, Size};
use crate::theme::{self, pal};

const TOAST_TTL: Duration = Duration::from_millis(3400);
const EDGE: f32 = 20.0;
const STACK_GAP: f32 = 8.0;
const TOAST_ICON: f32 = 16.0;
const CHIP: f32 = 44.0;

pub const TOAST_RISE: f32 = 8.0;
pub const TOAST_DROP: f32 = 6.0;

pub fn toast_motion(secs: f32, leaving: bool) -> (f32, f32) {
    if !anim::enabled() {
        return if leaving && secs >= crate::tokens::MOTION_TOAST_OUT { (TOAST_DROP, 0.0) } else { (0.0, 1.0) };
    }
    if leaving {
        let t = (secs / crate::tokens::MOTION_TOAST_OUT).clamp(0.0, 1.0);
        let e = t * t;
        (TOAST_DROP * e, 1.0 - e)
    } else {
        let t = (secs / crate::tokens::MOTION_TOAST_IN).clamp(0.0, 1.0);
        let e = 1.0 - (1.0 - t).powi(3);
        (TOAST_RISE * (1.0 - e), e)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Ok,
    Info,
    Warn,
    Danger,
}

impl Tone {
    pub fn label(self) -> &'static str {
        match self {
            Tone::Ok => "Done",
            Tone::Info => "Note",
            Tone::Warn => "Warning",
            Tone::Danger => "Error",
        }
    }

    pub fn toast_icon(self) -> (Icon, Color32) {
        let p = pal();
        let readable = |c: Color32| if theme::contrast(c, p.toast_bg) >= 3.0 { c } else { p.toast_text };
        match self {
            Tone::Ok => (Icon::Check, p.toast_ok),
            Tone::Info => (Icon::Info, p.toast_text),
            Tone::Warn => (Icon::Warning, readable(p.warn)),
            Tone::Danger => (Icon::Warning, readable(if p.dark { p.danger_hi } else { p.danger })),
        }
    }

    pub fn ask_chip(self) -> (Icon, Color32, Color32) {
        let p = pal();
        match self {
            Tone::Danger => (Icon::Warning, p.danger_soft, p.danger_hi),
            Tone::Warn => (Icon::Warning, p.signal_soft, p.signal_hi),
            _ => (Icon::Info, p.signal_soft, p.signal_hi),
        }
    }
}

struct Prompt {
    hint: String,
    text: String,
    focused: bool,
}

enum Kind<A> {
    Toast {
        offer: Option<(String, A)>,
    },
    Ask {
        yes: String,
        action: A,
        prompt: Option<Prompt>,
    },
}

struct Item<A> {
    id: u64,
    title: String,
    body: String,
    tone: Tone,
    kind: Kind<A>,
    born: Instant,
    dying: Option<Instant>,
}

impl<A> Item<A> {
    fn modal(&self) -> bool {
        matches!(self.kind, Kind::Ask { .. })
    }
}

pub struct Answer<A> {
    pub action: A,
    pub text: Option<String>,
}

pub struct Deck<A> {
    items: Vec<Item<A>>,
    next: u64,
}

impl<A> Default for Deck<A> {
    fn default() -> Self {
        Deck {
            items: Vec::new(),
            next: 1,
        }
    }
}

impl<A> Deck<A> {
    fn push(&mut self, item: Kind<A>, title: &str, body: &str, tone: Tone) {
        let id = self.next;
        self.next += 1;
        while self.items.iter().filter(|i| !i.modal()).count() >= 4 {
            if let Some(pos) = self.items.iter().position(|i| !i.modal()) {
                self.items.remove(pos);
            } else {
                break;
            }
        }
        self.items.push(Item {
            id,
            title: title.to_string(),
            body: body.to_string(),
            tone,
            kind: item,
            born: Instant::now(),
            dying: None,
        });
    }

    pub fn say(&mut self, title: &str, body: &str, tone: Tone) {
        self.push(Kind::Toast { offer: None }, title, body, tone);
    }

    pub fn ok(&mut self, title: &str, body: &str) {
        self.say(title, body, Tone::Ok);
    }

    pub fn offer(&mut self, title: &str, body: &str, tone: Tone, label: &str, action: A) {
        self.push(Kind::Toast { offer: Some((label.to_string(), action)) }, title, body, tone);
    }

    pub fn warn(&mut self, title: &str, body: &str) {
        self.say(title, body, Tone::Warn);
    }

    pub fn ask(&mut self, title: &str, body: &str, yes: &str, tone: Tone, action: A) {
        self.push(
            Kind::Ask {
                yes: yes.to_string(),
                action,
                prompt: None,
            },
            title,
            body,
            tone,
        );
    }

    pub fn prompt(
        &mut self,
        title: &str,
        body: &str,
        hint: &str,
        seed: &str,
        yes: &str,
        action: A,
    ) {
        self.push(
            Kind::Ask {
                yes: yes.to_string(),
                action,
                prompt: Some(Prompt {
                    hint: hint.to_string(),
                    text: seed.to_string(),
                    focused: false,
                }),
            },
            title,
            body,
            Tone::Info,
        );
    }

    pub fn asking(&self) -> bool {
        self.items.iter().any(|i| i.modal() && i.dying.is_none())
    }

    pub fn dismiss_top(&mut self) -> bool {
        if let Some(item) = self
            .items
            .iter_mut()
            .rev()
            .find(|i| i.modal() && i.dying.is_none())
        {
            item.dying = Some(Instant::now());
            return true;
        }
        false
    }

    #[allow(dead_code)]
    pub fn take_top(&mut self, text: Option<String>) -> Option<Answer<A>> {
        let pos = self
            .items
            .iter()
            .rposition(|i| i.modal() && i.dying.is_none())?;
        let item = self.items.remove(pos);
        match item.kind {
            Kind::Ask { action, prompt, .. } => Some(Answer {
                action,
                text: text.or_else(|| prompt.map(|q| q.text)),
            }),
            Kind::Toast { .. } => None,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Option<Answer<A>> {
        let fall = Duration::from_secs_f32(crate::tokens::MOTION_TOAST_OUT);
        self.items.retain(|i| match i.dying {
            Some(t) => t.elapsed() < fall,
            None => true,
        });
        for i in self.items.iter_mut() {
            if !i.modal() && i.dying.is_none() && i.born.elapsed() > TOAST_TTL {
                i.dying = Some(Instant::now());
            }
        }
        if self.items.is_empty() {
            return None;
        }
        anim::keep_going(ctx);

        let screen = ctx.screen_rect();
        let modal = self.items.iter().any(|i| i.modal() && i.dying.is_none());

        if modal {
            let veil = anim::ease(ctx, "ncf-veil", true, crate::tokens::MOTION_BASE);
            egui::Area::new(egui::Id::new("ncf-scrim"))
                .order(egui::Order::Foreground)
                .fixed_pos(screen.min)
                .interactable(true)
                .show(ctx, |ui| {
                    let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                    let s = pal().scrim();
                    ui.painter().rect_filled(rect, egui::Rounding::ZERO, theme::wash(s, (s.a() as f32 * veil) as u8));
                });
        } else {
            ctx.animate_bool_with_time(egui::Id::new("ncf-veil"), false, 0.0);
        }

        let mut answer = None;
        let mut dismiss: Option<u64> = None;
        let mut confirm: Option<u64> = None;

        let mut toast_y = screen.bottom() - EDGE;

        for idx in (0..self.items.len()).rev() {
            let (id, is_modal) = (self.items[idx].id, self.items[idx].modal());
            let leaving = self.items[idx].dying.is_some();
            let secs = match self.items[idx].dying {
                Some(d) => d.elapsed().as_secs_f32(),
                None => self.items[idx].born.elapsed().as_secs_f32(),
            };
            let size = self.card_size(ctx, idx);
            let (rect, alpha) = if is_modal {
                let t = if leaving {
                    1.0 - (secs / crate::tokens::MOTION_TOAST_OUT).clamp(0.0, 1.0)
                } else {
                    (secs / crate::tokens::MOTION_BASE).clamp(0.0, 1.0)
                };
                let e = if anim::enabled() { 1.0 - (1.0 - t).powi(3) } else if leaving { t } else { 1.0 };
                let scale = 0.97 + 0.03 * e;
                (Rect::from_center_size(screen.center(), size * scale), e)
            } else {
                let (offset, alpha) = toast_motion(secs, leaving);
                let rest = toast_y - size.y;
                toast_y = rest - STACK_GAP;
                (Rect::from_min_size(Pos2::new(screen.right() - EDGE - size.x, rest + offset), size), alpha)
            };

            match self.card(ctx, idx, rect, alpha) {
                CardOut::None => {}
                CardOut::Dismiss => dismiss = Some(id),
                CardOut::Confirm => confirm = Some(id),
            }

            if !is_modal && toast_y < screen.top() + 120.0 {
                break;
            }
        }

        if let Some(id) = confirm {
            if let Some(pos) = self.items.iter().position(|i| i.id == id) {
                let item = self.items.remove(pos);
                match item.kind {
                    Kind::Ask { action, prompt, .. } => {
                        answer = Some(Answer {
                            action,
                            text: prompt.map(|p| p.text),
                        });
                    }
                    Kind::Toast { offer: Some((_, action)) } => {
                        answer = Some(Answer { action, text: None });
                    }
                    Kind::Toast { offer: None } => {}
                }
            }
        } else if let Some(id) = dismiss {
            if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                item.dying = Some(Instant::now());
            }
        }
        answer
    }

    fn card_size(&self, ctx: &egui::Context, idx: usize) -> Vec2 {
        let item = &self.items[idx];
        let width_of = |text: &str, font: egui::FontId| -> f32 {
            if text.is_empty() {
                0.0
            } else {
                theme::tracked_width(ctx, text, font, 0.0)
            }
        };
        if let Kind::Toast { offer } = &item.kind {
            let title = width_of(&item.title, theme::font_med(theme::T_SM));
            let body = width_of(&crate::ui::elide(&item.body, 46), theme::font(theme::T_SM));
            let action = offer.as_ref().map(|(l, _)| width_of(l, theme::font_type(crate::tokens::TYPE_BUTTON_SM)) + 24.0 + 10.0).unwrap_or(0.0);
            let right = if offer.is_some() { 8.0 } else { 14.0 };
            let w = (14.0 + TOAST_ICON + 10.0 + title + if body > 0.0 { 8.0 + body } else { 0.0 } + action + right).clamp(200.0, 520.0);
            let h = 16.0 + if offer.is_some() { Size::Sm.height() } else { 24.0 };
            return Vec2::new(w, h);
        }

        let width = crate::tokens::LAYOUT_DIALOG_SM_W;
        let wrap = width - crate::tokens::LAYOUT_DIALOG_PAD * 2.0;
        let title_h = theme::type_galley(ctx, &item.title, crate::tokens::TYPE_DIALOG, Color32::WHITE).rect.height();
        let body_h = if item.body.is_empty() {
            0.0
        } else {
            ctx.fonts(|f| f.layout(item.body.clone(), theme::font(theme::T_BODY), Color32::WHITE, wrap).rect.height()) + 6.0
        };
        let prompt_h = if let Kind::Ask { prompt: Some(_), .. } = &item.kind { 14.0 + crate::tokens::LAYOUT_CONTROL_H } else { 0.0 };
        let pad = crate::tokens::LAYOUT_DIALOG_PAD;
        let h = pad + CHIP + 14.0 + title_h + body_h + prompt_h + pad + FOOT_PAD_Y * 2.0 + Size::Md.height();
        Vec2::new(width, h)
    }

    fn card(&mut self, ctx: &egui::Context, idx: usize, rect: Rect, alpha: f32) -> CardOut {
        let p = pal();
        let mut out = CardOut::None;
        let tone = self.items[idx].tone;
        let is_modal = self.items[idx].modal();

        egui::Area::new(egui::Id::new(("ncf-alert", self.items[idx].id)))
            .order(egui::Order::Tooltip)
            .fixed_pos(rect.min)
            .movable(false)
            .show(ctx, |ui| {
                ui.set_width(rect.width());
                ui.multiply_opacity(alpha);
                let painter = ui.painter().clone();

                if !is_modal {
                    let round = egui::Rounding::same(theme::R_MD);
                    theme::shadow(&painter, rect, theme::R_MD, theme::Lift::Float);
                    painter.rect_filled(rect, round, p.toast_bg);
                    let mid = rect.center().y;
                    let (icon, ink) = tone.toast_icon();
                    icons::draw(&painter, Rect::from_center_size(Pos2::new(rect.left() + 14.0 + TOAST_ICON * 0.5, mid), Vec2::splat(TOAST_ICON)), icon, ink);
                    let x = rect.left() + 14.0 + TOAST_ICON + 10.0;
                    let tw = theme::tracked_text(&painter, Pos2::new(x, mid), &self.items[idx].title, theme::font_med(theme::T_SM), p.toast_text, 0.0);
                    if !self.items[idx].body.is_empty() {
                        theme::tracked_text(&painter, Pos2::new(x + tw + 8.0, mid), &crate::ui::elide(&self.items[idx].body, 46), theme::font(theme::T_SM), theme::wash(p.toast_text, 170), 0.0);
                    }
                    let (_, resp) = ui.allocate_exact_size(rect.size(), Sense::click());
                    if let Kind::Toast { offer: Some((label, _)) } = &self.items[idx].kind {
                        let font = theme::font_type(crate::tokens::TYPE_BUTTON_SM);
                        let w = theme::tracked_width(ctx, label, font.clone(), 0.0) + 24.0;
                        let b = Rect::from_min_size(Pos2::new(rect.right() - 8.0 - w, mid - Size::Sm.height() * 0.5), Vec2::new(w, Size::Sm.height()));
                        let act = ui.interact(b, ui.id().with(("ncf-toast-act", self.items[idx].id)), Sense::click());
                        let hot = anim::ease(ctx, act.id, act.hovered(), crate::tokens::MOTION_QUICK);
                        painter.rect_filled(b, egui::Rounding::same(theme::R_SM), theme::wash(p.toast_text, (34.0 * hot) as u8));
                        painter.text(b.center(), egui::Align2::CENTER_CENTER, label, font, p.toast_text);
                        crate::ui::focus(ui, &act, b, theme::R_SM);
                        if act.clicked() {
                            out = CardOut::Confirm;
                        }
                    }
                    if resp.clicked() && matches!(out, CardOut::None) {
                        out = CardOut::Dismiss;
                    }
                    return;
                }

                let round = egui::Rounding::same(theme::R_XL);
                theme::shadow(&painter, rect, theme::R_XL, theme::Lift::Lift);
                painter.rect_filled(rect, round, p.menu_bg);
                painter.rect_stroke(rect.shrink(0.5), round, Stroke::new(crate::tokens::LINE, p.line_strong));
                let pad = crate::tokens::LAYOUT_DIALOG_PAD;
                let left = rect.left() + pad;
                let width = rect.width() - pad * 2.0;
                let mut y = rect.top() + pad;
                let (icon, chip_fill, chip_ink) = tone.ask_chip();
                crate::ui::icon_chip(&painter, Pos2::new(left + CHIP * 0.5, y + CHIP * 0.5), CHIP, icon, chip_fill, chip_ink);
                y += CHIP + 14.0;
                let title = theme::type_galley(ctx, &self.items[idx].title, crate::tokens::TYPE_DIALOG, p.text);
                let th = title.rect.height();
                painter.galley(Pos2::new(left, y), title, p.text);
                y += th;
                if !self.items[idx].body.is_empty() {
                    y += 6.0;
                    let galley = painter.layout(self.items[idx].body.clone(), theme::font(theme::T_BODY), p.text_2, width);
                    let h = galley.rect.height();
                    painter.galley(Pos2::new(left, y), galley, p.text_2);
                    y += h;
                }

                let has_prompt = matches!(&self.items[idx].kind, Kind::Ask { prompt: Some(_), .. });
                if has_prompt {
                    y += 14.0;
                    let field = Rect::from_min_size(Pos2::new(left, y), Vec2::new(width, crate::tokens::LAYOUT_CONTROL_H));
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(Layout::top_down(Align::Min)));
                    let field_id = egui::Id::new(("ncf-alert-field", self.items[idx].id));
                    if let Kind::Ask { prompt: Some(pr), .. } = &mut self.items[idx].kind {
                        let resp = crate::ui::Field::new(&mut pr.text).hint(&pr.hint).width(width).id(field_id).show(&mut child);
                        if !pr.focused {
                            resp.request_focus();
                            pr.focused = true;
                        }
                        if resp.lost_focus() && child.input(|i| i.key_pressed(egui::Key::Enter)) {
                            out = CardOut::Confirm;
                        }
                    }
                }

                let foot_h = FOOT_PAD_Y * 2.0 + Size::Md.height();
                let foot_top = rect.bottom() - foot_h;
                painter.line_segment([Pos2::new(rect.left(), foot_top + 0.5), Pos2::new(rect.right(), foot_top + 0.5)], Stroke::new(crate::tokens::LINE, p.line));
                let yes = match &self.items[idx].kind {
                    Kind::Ask { yes, .. } => yes.clone(),
                    _ => String::new(),
                };
                let row = Rect::from_min_max(Pos2::new(rect.left() + FOOT_PAD_X, foot_top + FOOT_PAD_Y), Pos2::new(rect.right() - FOOT_PAD_X, rect.bottom() - FOOT_PAD_Y));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(Layout::right_to_left(Align::Center)));
                child.spacing_mut().item_spacing.x = FOOT_GAP;
                let kind = if tone == Tone::Danger { crate::ui::Kind::Danger } else { crate::ui::Kind::Primary };
                let yes_id = egui::Id::new(("ncf-alert-yes", self.items[idx].id));
                if Btn::new(&yes).kind(kind).id(yes_id).show(&mut child).clicked() {
                    out = CardOut::Confirm;
                }
                if Btn::ghost("Cancel").id(egui::Id::new(("ncf-alert-no", self.items[idx].id))).show(&mut child).clicked() {
                    out = CardOut::Dismiss;
                }
                ui.allocate_space(Vec2::new(rect.width(), 0.0));
            });

        if is_modal && self.items[idx].dying.is_none() {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                out = CardOut::Dismiss;
            }
            let has_prompt = matches!(&self.items[idx].kind, Kind::Ask { prompt: Some(_), .. });
            if enter_confirms(tone, has_prompt) && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
                out = CardOut::Confirm;
            }
        }
        out
    }
}

const FOOT_PAD_X: f32 = 18.0;
const FOOT_PAD_Y: f32 = 14.0;
const FOOT_GAP: f32 = 10.0;

pub fn enter_confirms(tone: Tone, has_prompt: bool) -> bool {
    !has_prompt && tone != Tone::Danger
}

enum CardOut {
    None,
    Dismiss,
    Confirm,
}
