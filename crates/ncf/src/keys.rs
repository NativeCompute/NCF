use eframe::egui::{self, Align, Key, KeyboardShortcut, Layout, Rect, Sense, Stroke, Vec2};
pub use eframe::egui::Modifiers;

use crate::icons::Icon;
use crate::theme::{self, pal};
use crate::{anim, ui, Os};

pub const DIGITS: [Key; 9] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];

pub fn shortcut(modifiers: Modifiers, key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(modifiers, key)
}

pub fn chord(modifiers: Modifiers, key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(
        Modifiers {
            alt: modifiers.alt,
            shift: modifiers.shift,
            command: modifiers.command || modifiers.ctrl || modifiers.mac_cmd,
            ctrl: false,
            mac_cmd: false,
        },
        key,
    )
}

pub fn text(c: &KeyboardShortcut) -> String {
    spell(c, "Ctrl", "Alt")
}

pub fn label(c: &KeyboardShortcut) -> String {
    label_for(c, crate::OS)
}

pub fn label_for(c: &KeyboardShortcut, os: Os) -> String {
    spell(c, os.command_key(), os.alt_key())
}

fn spell(c: &KeyboardShortcut, command: &str, alt: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if c.modifiers.command || c.modifiers.ctrl {
        parts.push(command);
    }
    if c.modifiers.alt {
        parts.push(alt);
    }
    if c.modifiers.shift {
        parts.push("Shift");
    }
    let key = match c.logical_key {
        Key::Comma => ",",
        Key::Period => ".",
        Key::Plus => "+",
        Key::Equals => "=",
        Key::Minus => "-",
        Key::Slash => "/",
        Key::Backslash => "\\",
        Key::Semicolon => ";",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Backtick => "`",
        Key::Quote => "'",
        k => k.name(),
    };
    parts.push(key);
    parts.join("+")
}

pub fn parse(s: &str) -> Option<KeyboardShortcut> {
    let s = s.trim();
    let (mods, key) = match s.strip_suffix("++") {
        Some(head) => (head, "+"),
        None => match s.rsplit_once('+') {
            Some((m, k)) => (m, k),
            None => ("", s),
        },
    };
    let mut m = Modifiers::NONE;
    for part in mods.split('+').map(str::trim).filter(|p| !p.is_empty()) {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "cmd" | "command" => m.command = true,
            "alt" | "option" => m.alt = true,
            "shift" => m.shift = true,
            _ => return None,
        }
    }
    let key = match key.trim() {
        "," => Key::Comma,
        "." => Key::Period,
        "+" => Key::Plus,
        "=" => Key::Equals,
        "-" => Key::Minus,
        "/" => Key::Slash,
        "\\" => Key::Backslash,
        ";" => Key::Semicolon,
        "[" => Key::OpenBracket,
        "]" => Key::CloseBracket,
        "`" => Key::Backtick,
        "'" => Key::Quote,
        k => {
            let mut c = k.chars();
            let capital = c.next().map(|f| f.to_ascii_uppercase().to_string() + &c.as_str().to_ascii_lowercase());
            Key::from_name(k)
                .or_else(|| capital.as_deref().and_then(Key::from_name))
                .or_else(|| Key::from_name(&k.to_ascii_uppercase()))?
        }
    };
    Some(KeyboardShortcut::new(m, key))
}

pub fn refused(c: &KeyboardShortcut, web: bool) -> Option<&'static str> {
    refused_for(c, web, crate::OS)
}

pub fn typing_key(k: Key) -> bool {
    let name = k.name();
    name.chars().count() == 1
        || matches!(
            k,
            Key::Comma
                | Key::Period
                | Key::Plus
                | Key::Equals
                | Key::Minus
                | Key::Slash
                | Key::Backslash
                | Key::Semicolon
                | Key::OpenBracket
                | Key::CloseBracket
                | Key::Backtick
                | Key::Quote
                | Key::Space
        )
}

pub fn refused_for(c: &KeyboardShortcut, web: bool, os: Os) -> Option<&'static str> {
    let m = c.modifiers;
    let k = c.logical_key;
    let mac = os.is_mac();
    let function = matches!(
        k,
        Key::F1 | Key::F2 | Key::F3 | Key::F4 | Key::F5 | Key::F6 | Key::F7 | Key::F8 | Key::F9 | Key::F10 | Key::F11 | Key::F12
    );
    if !(m.command || m.ctrl || m.alt || function) {
        return Some(if mac { "Add Cmd or Option: a plain key is for typing." } else { "Add Ctrl or Alt: a plain key is for typing." });
    }
    if matches!(k, Key::Escape | Key::Tab | Key::Backspace | Key::Delete) && !(mac && (m.command || m.ctrl) && k == Key::Tab) {
        return Some("That key belongs to the page.");
    }
    if m.alt && !(m.command || m.ctrl) && matches!(k, Key::ArrowUp | Key::ArrowDown) {
        return Some(if mac { "Option+Up and Down move a block in the script." } else { "Alt+Up and Down move a block in the script." });
    }
    if mac && m.alt && !(m.command || m.ctrl) && typing_key(k) {
        return Some("On a Mac, Option with a letter or number types a character. Add Cmd.");
    }
    if mac && (m.command || m.ctrl) {
        let system = matches!(k, Key::Q | Key::Tab | Key::Space | Key::Backtick)
            || (k == Key::H && !m.shift)
            || (m.shift && matches!(k, Key::Num3 | Key::Num4 | Key::Num5));
        if system {
            return Some("macOS keeps that one for itself.");
        }
    }
    if (m.command || m.ctrl) && !m.alt && !m.shift && matches!(k, Key::C | Key::V | Key::X | Key::A) {
        return Some("That is copy, cut, paste or select all.");
    }
    if web {
        let ctrl = m.command || m.ctrl;
        let browser = ctrl
            && !m.alt
            && (matches!(k, Key::N | Key::T | Key::W | Key::Tab | Key::PageUp | Key::PageDown)
                || (!m.shift && DIGITS.contains(&k))
                || (!m.shift && matches!(k, Key::Num8 | Key::Num9)));
        if browser || matches!(k, Key::F5 | Key::F11 | Key::F12) {
            return Some("Your browser keeps that one for itself.");
        }
    }
    None
}

pub trait Command: Copy + Eq + std::fmt::Debug + 'static {
    fn all() -> Vec<Self>;
    fn slug(self) -> String;
    fn label(self) -> String;
    fn group(self) -> &'static str;
    fn defaults(self, web: bool) -> Vec<KeyboardShortcut>;
    fn from_slug(s: &str) -> Option<Self> {
        Self::all().into_iter().find(|c| c.slug() == s)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Keymap<C: Command> {
    custom: Vec<(C, KeyboardShortcut)>,
}

impl<C: Command> Default for Keymap<C> {
    fn default() -> Self {
        Keymap { custom: Vec::new() }
    }
}

impl<C: Command> Keymap<C> {
    pub fn chords(&self, cmd: C, web: bool) -> Vec<KeyboardShortcut> {
        match self.custom.iter().find(|(c, _)| *c == cmd) {
            Some((_, k)) => vec![*k],
            None => cmd.defaults(web),
        }
    }

    pub fn label(&self, cmd: C, web: bool) -> String {
        self.chords(cmd, web).first().map(label).unwrap_or_default()
    }

    pub fn is_custom(&self, cmd: C) -> bool {
        self.custom.iter().any(|(c, _)| *c == cmd)
    }

    pub fn is_default(&self) -> bool {
        self.custom.is_empty()
    }

    pub fn set(&mut self, cmd: C, chord: KeyboardShortcut, web: bool) {
        self.custom.retain(|(c, _)| *c != cmd);
        if cmd.defaults(web).first() != Some(&chord) {
            self.custom.push((cmd, chord));
        }
    }

    pub fn reset(&mut self, cmd: C) {
        self.custom.retain(|(c, _)| *c != cmd);
    }

    pub fn reset_all(&mut self) {
        self.custom.clear();
    }

    pub fn taken_by(&self, chord: &KeyboardShortcut, except: C, commands: &[C], web: bool) -> Option<C> {
        commands
            .iter()
            .copied()
            .filter(|c| *c != except)
            .find(|c| self.chords(*c, web).contains(chord))
    }

    pub fn listen(&self, commands: &[C], web: bool) -> Vec<(C, KeyboardShortcut)> {
        let mut out: Vec<(C, KeyboardShortcut)> = commands
            .iter()
            .flat_map(|c| self.chords(*c, web).into_iter().map(move |k| (*c, k)))
            .collect();
        let weight = |k: &KeyboardShortcut| k.modifiers.alt as u8 + k.modifiers.shift as u8;
        out.sort_by_key(|(_, k)| std::cmp::Reverse(weight(k)));
        out
    }

    pub fn serialize(&self) -> String {
        self.custom
            .iter()
            .map(|(c, k)| format!("key.{} = {}\n", c.slug(), text(k)))
            .collect()
    }

    pub fn parse_line(&mut self, key: &str, value: &str) -> bool {
        let Some(slug) = key.strip_prefix("key.") else {
            return false;
        };
        if let (Some(cmd), Some(chord)) = (C::from_slug(slug.trim()), parse(value)) {
            self.custom.retain(|(c, _)| *c != cmd);
            if refused_for(&chord, false, crate::OS).is_none() {
                self.custom.push((cmd, chord));
            }
        }
        true
    }
}

// capture here---

#[derive(Clone, Debug, PartialEq)]
pub struct Capture<C: Command> {
    pub listening: Option<C>,
    pub refusal: Option<(C, String)>,
}

impl<C: Command> Default for Capture<C> {
    fn default() -> Self {
        Capture { listening: None, refusal: None }
    }
}

impl<C: Command> Capture<C> {
    pub fn poll(&mut self, ctx: &egui::Context, keymap: &mut Keymap<C>, commands: &[C], web: bool) -> bool {
        let Some(cmd) = self.listening else {
            return false;
        };
        let pressed = ctx.input_mut(|i| {
            let mut found = None;
            i.events.retain(|e| match e {
                egui::Event::Key { key, pressed: true, modifiers, .. } => {
                    if found.is_none() {
                        found = Some((*key, *modifiers));
                    }
                    false
                }
                egui::Event::Key { .. } | egui::Event::Text(_) => false,
                _ => true,
            });
            found
        });
        let Some((key, mods)) = pressed else {
            return false;
        };
        if key == Key::Escape && !(mods.ctrl || mods.command || mods.alt || mods.shift) {
            self.listening = None;
            self.refusal = None;
            return false;
        }
        let c = chord(mods, key);
        if let Some(why) = refused(&c, web) {
            self.refusal = Some((cmd, format!("{}: {why}", label(&c))));
            return false;
        }
        if let Some(other) = keymap.taken_by(&c, cmd, commands, web) {
            self.refusal = Some((cmd, format!("{} is already {}. Give that one another shortcut first.", label(&c), other.label())));
            return false;
        }
        keymap.set(cmd, c, web);
        self.listening = None;
        self.refusal = None;
        true
    }
}

pub fn fired<C: Command>(ctx: &egui::Context, keymap: &Keymap<C>, commands: &[C], web: bool) -> Vec<C> {
    let mut out = Vec::new();
    for (cmd, chord) in keymap.listen(commands, web) {
        if ctx.input_mut(|i| i.consume_shortcut(&chord)) && !out.contains(&cmd) {
            out.push(cmd);
        }
    }
    out
}

// keyboard settings here---

pub fn settings_ui<C: Command>(ui: &mut egui::Ui, keymap: &mut Keymap<C>, capture: &mut Capture<C>, commands: &[C], web: bool) -> bool {
    let p = pal();
    let mut changed = false;
    ui::caption(ui, "Click a shortcut, then press the keys you want it to be. Esc cancels.");
    ui.add_space(6.0);
    if !keymap.is_default() && ui::button(ui, "Reset all to default", Some(Icon::Refresh), false) {
        keymap.reset_all();
        capture.listening = None;
        capture.refusal = None;
        changed = true;
    }
    ui.add_space(4.0);
    let mut groups: Vec<&'static str> = Vec::new();
    for c in commands {
        if !groups.contains(&c.group()) {
            groups.push(c.group());
        }
    }
    for group in groups {
        ui::section(ui, group);
        for cmd in commands.iter().copied().filter(|c| c.group() == group) {
            let listening = capture.listening == Some(cmd);
            let custom = keymap.is_custom(cmd);
            ui.horizontal(|ui| {
                ui.set_min_height(28.0);
                ui.label(egui::RichText::new(cmd.label()).font(theme::font(theme::T_SM)).color(p.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if custom {
                        let back = cmd.defaults(web).first().map(label).unwrap_or_default();
                        if ui::icon_button(ui, Icon::Refresh, &format!("Back to {back}"), 24.0) {
                            keymap.reset(cmd);
                            capture.refusal = None;
                            changed = true;
                        }
                    }
                    let chords: Vec<String> = keymap.chords(cmd, web).iter().map(label).collect();
                    let label = if listening { "Press keys…".to_string() } else { chords.join("  or  ") };
                    if keycap(ui, &label, listening, custom) {
                        capture.listening = if listening { None } else { Some(cmd) };
                        capture.refusal = None;
                    }
                });
            });
            if let Some((c, why)) = &capture.refusal {
                if *c == cmd {
                    ui.label(egui::RichText::new(why).font(theme::font(theme::T_CAP)).color(p.warn));
                }
            }
        }
        ui.add_space(4.0);
    }
    changed
}

pub const CAP_H: f32 = 18.0;
pub const CAP_PAD: f32 = 6.0;
pub const CAP_RADIUS: f32 = 6.0;

pub fn cap_size(ctx: &egui::Context, text: &str) -> Vec2 {
    Vec2::new(theme::tracked_width(ctx, text, theme::font_type(crate::tokens::TYPE_KBD), 0.0) + CAP_PAD * 2.0, CAP_H)
}

pub fn cap_at(painter: &egui::Painter, rect: Rect, text: &str) {
    let p = pal();
    let round = egui::Rounding::same(CAP_RADIUS);
    painter.rect_filled(rect, round, p.sunken);
    painter.rect_stroke(rect.shrink(0.5), round, Stroke::new(crate::tokens::LINE, p.line));
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, text, theme::font_type(crate::tokens::TYPE_KBD), p.text_2);
}

pub fn cap_text(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(cap_size(ui.ctx(), text), egui::Sense::hover());
    cap_at(ui.painter(), rect, text);
    resp
}

pub fn cap(ui: &mut egui::Ui, c: &KeyboardShortcut) -> egui::Response {
    cap_text(ui, &label(c))
}

pub fn keycap(ui: &mut egui::Ui, text: &str, listening: bool, custom: bool) -> bool {
    let p = pal();
    let font = theme::font_type(crate::tokens::TYPE_KBD);
    let g = ui.painter().layout_no_wrap(text.to_string(), font, p.text);
    let size = Vec2::new(g.rect.width() + 20.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), crate::tokens::MOTION_QUICK);
    let round = egui::Rounding::same(CAP_RADIUS);
    let fill = if listening { p.signal_soft } else { theme::mix(p.sunken, p.hover_fill(), hot) };
    ui.painter().rect_filled(rect, round, fill);
    let edge = if listening {
        p.signal
    } else if custom {
        p.line_strong
    } else {
        theme::mix(p.line, p.line_strong, hot)
    };
    ui.painter().rect_stroke(rect.shrink(0.5), round, Stroke::new(crate::tokens::LINE, edge));
    let ink = if listening || custom { p.text } else { theme::mix(p.text_2, p.text, hot) };
    let at = Rect::from_center_size(rect.center(), g.rect.size()).min;
    ui.painter().galley(at, g, ink);
    if listening {
        anim::keep_going(ui.ctx());
    }
    crate::ui::focus(ui, &resp, rect, CAP_RADIUS);
    crate::ui::pointing(ui, &resp);
    crate::ui::tip(resp, if listening { "Press the keys · Esc cancels" } else { "Click, then press the keys you want" }, None).clicked()
}
