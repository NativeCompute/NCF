use eframe::egui::{self, Pos2, Rect, Sense, Stroke, Vec2, ViewportCommand};

use crate::anim;
use crate::theme::{self, pal};
use crate::Os;

pub const TITLE_H: f32 = crate::tokens::LAYOUT_TITLEBAR_H;
pub const MARK: f32 = crate::tokens::LAYOUT_MARK;
pub const WINDOW_BUTTON: f32 = 32.0;
pub const WINDOW_GAP: f32 = 4.0;
pub const TRAFFIC_LIGHTS: f32 = 78.0;
pub const MIN_SIZE: Vec2 = Vec2::new(880.0, 580.0);

pub fn native_frame(os: Os) -> bool {
    os.is_mac()
}

pub fn viewport(builder: egui::ViewportBuilder, os: Os) -> egui::ViewportBuilder {
    if native_frame(os) {
        builder
            .with_decorations(true)
            .with_transparent(false)
            .with_resizable(true)
            .with_fullsize_content_view(true)
            .with_title_shown(false)
            .with_titlebar_shown(false)
            .with_titlebar_buttons_shown(true)
    } else {
        builder.with_transparent(false).with_decorations(false)
    }
}

pub fn fit(want: Vec2, monitor: Option<Vec2>, os: Os) -> Vec2 {
    let Some(m) = monitor.filter(|m| m.x > 0.0 && m.y > 0.0) else {
        return want;
    };
    let room = if os.is_mac() { Vec2::new(60.0, 140.0) } else { Vec2::new(40.0, 80.0) };
    let most = (m - room).max(Vec2::new(480.0, 360.0));
    want.min(most)
}

pub fn clear_color(_os: Os, fill: egui::Color32) -> [f32; 4] {
    egui::Rgba::from(fill).to_array()
}

pub fn system_corners(frame: &eframe::Frame) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use std::sync::atomic::{AtomicBool, Ordering};
        use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
        static DONE: AtomicBool = AtomicBool::new(false);
        if DONE.load(Ordering::Relaxed) {
            return;
        }
        if let Ok(handle) = frame.window_handle() {
            if let RawWindowHandle::Win32(h) = handle.as_raw() {
                let pref: i32 = DWMWCP_ROUND;
                unsafe {
                    DwmSetWindowAttribute(h.hwnd.get() as _, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &pref as *const i32 as *const _, std::mem::size_of::<i32>() as u32);
                }
                DONE.store(true, Ordering::Relaxed);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = frame;
}

pub fn maximized(ctx: &egui::Context) -> bool {
    crate::WEB || ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

pub fn fullscreen(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
}

pub fn window_radius(_ctx: &egui::Context, _radius: f32) -> f32 {
    0.0
}

pub fn title_inset(os: Os, fullscreen: bool) -> f32 {
    if native_frame(os) && !fullscreen {
        TRAFFIC_LIGHTS
    } else {
        crate::tokens::LAYOUT_TITLEBAR_PAD
    }
}

pub fn backdrop(ctx: &egui::Context, fill: egui::Color32) {
    let p = pal();
    let rect = ctx.screen_rect();
    let r = window_radius(ctx, theme::R_SM);
    let painter = ctx.layer_painter(egui::LayerId::background());
    if fill == p.void {
        theme::wallpaper(&painter, rect, r);
    } else {
        painter.rect_filled(rect, egui::Rounding::same(r), fill);
    }
    window_outline(&painter);
}

pub fn window_outline(painter: &egui::Painter) {
    if crate::WEB || native_frame(crate::OS) {
        return;
    }
    let p = pal();
    let rect = painter.ctx().screen_rect();
    let r = window_radius(painter.ctx(), theme::R_SM);
    painter.rect_stroke(
        rect.shrink(0.5),
        egui::Rounding::same(r),
        Stroke::new(1.0_f32, if p.dark { p.glass_line } else { p.line_strong }),
    );
}

pub fn column_guides(painter: &egui::Painter, rect: Rect) {
    let p = pal();
    let gutter = if rect.width() > 900.0 { crate::tokens::GUTTER_WIDE } else { 16.0 };
    let col = p.guide;
    let span = rect.width() - 2.0 * gutter;
    if span <= 0.0 {
        return;
    }
    let n = crate::tokens::COLUMNS;
    for i in 0..n {
        let x = (rect.left() + gutter + span * i as f32 / n as f32).round() + 0.5;
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(1.0_f32, col),
        );
    }
}

pub fn title_bar(ui: &mut egui::Ui, ctx: &egui::Context, app: &crate::AppInfo, extra: impl FnOnce(&mut egui::Ui)) {
    title_bar_with(ui, ctx, app, None, |_| {}, extra);
}

pub const SEARCH_W: f32 = 380.0;

pub fn title_bar_with(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    app: &crate::AppInfo,
    crumb: Option<&str>,
    centre: impl FnOnce(&mut egui::Ui),
    extra: impl FnOnce(&mut egui::Ui),
) {
    let p = pal();
    let full = Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), TITLE_H));

    if !crate::WEB {
        let drag = ui.interact(full, ui.id().with("ncf-titlebar"), Sense { click: true, drag: true, focusable: false });
        if drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized(ctx)));
        }
    }

    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(full)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    row.spacing_mut().item_spacing.x = 9.0;
    row.add_space(title_inset(crate::OS, fullscreen(ctx)));

    row.spacing_mut().item_spacing.x = 10.0;
    let (mark, _) = row.allocate_exact_size(Vec2::splat(MARK), Sense::hover());
    theme::mesh(row.painter(), mark, crate::tokens::LAYOUT_MARK_RADIUS, theme::MeshKind::Mark);
    row.label(egui::RichText::new(app.name).font(theme::font_type(crate::tokens::TYPE_LANE)).color(p.text));
    if let Some(c) = crumb.filter(|c| !c.is_empty()) {
        row.label(egui::RichText::new("/").font(theme::font(theme::T_SM)).color(p.line_strong));
        row.label(egui::RichText::new(c).font(theme::font(theme::T_SM)).color(p.text_3));
    }
    row.spacing_mut().item_spacing.x = 9.0;
    let mid_w = SEARCH_W.min(full.width() * 0.34);
    let mid = Rect::from_center_size(full.center(), Vec2::new(mid_w, full.height()));
    let mid = Rect::from_min_max(Pos2::new(mid.left().max(row.cursor().min.x + 16.0), mid.top()), mid.max);
    if mid.width() > 160.0 {
        let mut m = ui.new_child(egui::UiBuilder::new().max_rect(mid).layout(egui::Layout::left_to_right(egui::Align::Center)));
        centre(&mut m);
    }

    let buttons = !crate::WEB && !native_frame(crate::OS);
    let gap = WINDOW_GAP;
    let strip_w = if buttons { WINDOW_BUTTON * 3.0 + gap * 2.0 + crate::tokens::LAYOUT_TITLEBAR_PAD * 0.5 } else { crate::tokens::LAYOUT_TITLEBAR_PAD };
    let strip = Rect::from_min_max(Pos2::new(full.right() - strip_w, full.top()), full.max);
    if buttons {
        let mut w = ui.new_child(egui::UiBuilder::new().max_rect(strip).layout(egui::Layout::left_to_right(egui::Align::Center)));
        w.spacing_mut().item_spacing.x = gap;
        if window_button(&mut w, Glyph::Min, "Minimise") {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        let max = maximized(ctx);
        if window_button(&mut w, if max { Glyph::Restore } else { Glyph::Max }, if max { "Restore" } else { "Maximise" }) {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
        }
        if window_button(&mut w, Glyph::Close, "Close") {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
    let rest = Rect::from_min_max(Pos2::new(row.cursor().min.x, full.top()), Pos2::new(strip.left() - gap * 2.0, full.bottom()));
    let mut e = ui.new_child(egui::UiBuilder::new().max_rect(rest).layout(egui::Layout::right_to_left(egui::Align::Center)));
    e.spacing_mut().item_spacing.x = gap;
    extra(&mut e);

    ui.advance_cursor_after_rect(full);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Glyph {
    Min,
    Max,
    Restore,
    Close,
}

fn window_button(ui: &mut egui::Ui, glyph: Glyph, name: &str) -> bool {
    let p = pal();
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(WINDOW_BUTTON), Sense::click());
    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), anim::HOVER);
    let close = glyph == Glyph::Close;
    if hot > 0.01 {
        let fill = if close { p.danger } else { p.hover_fill() };
        ui.painter().rect_filled(rect, egui::Rounding::same(theme::R_SM), theme::wash(fill, (255.0 * hot) as u8));
    }
    let ink = theme::mix(p.text_2, if close { p.on_danger } else { p.text }, hot);
    crate::ui::focus(ui, &resp, rect, theme::R_SM);
    let resp = crate::ui::tip(resp, name, None);
    let c = rect.center();
    let s = 4.2;
    let stroke = Stroke::new(1.4_f32, ink);
    match glyph {
        Glyph::Min => {
            ui.painter().line_segment(
                [Pos2::new(c.x - s, c.y + 0.5), Pos2::new(c.x + s, c.y + 0.5)],
                stroke,
            );
        }
        Glyph::Max => {
            ui.painter().rect_stroke(
                Rect::from_center_size(c, Vec2::splat(s * 1.9)),
                egui::Rounding::same(2.0),
                stroke,
            );
        }
        Glyph::Restore => {
            ui.painter().rect_stroke(
                Rect::from_center_size(c + Vec2::new(-1.2, 1.2), Vec2::splat(s * 1.7)),
                egui::Rounding::same(2.0),
                stroke,
            );
            ui.painter().line_segment(
                [
                    Pos2::new(c.x - s * 0.05, c.y - s * 0.85),
                    Pos2::new(c.x + s * 1.05, c.y - s * 0.85),
                ],
                stroke,
            );
            ui.painter().line_segment(
                [
                    Pos2::new(c.x + s * 1.05, c.y - s * 0.85),
                    Pos2::new(c.x + s * 1.05, c.y + s * 0.2),
                ],
                stroke,
            );
        }
        Glyph::Close => {
            ui.painter()
                .line_segment([Pos2::new(c.x - s, c.y - s), Pos2::new(c.x + s, c.y + s)], stroke);
            ui.painter()
                .line_segment([Pos2::new(c.x + s, c.y - s), Pos2::new(c.x - s, c.y + s)], stroke);
        }
    }
    resp.clicked()
}

pub fn resize_handles(ctx: &egui::Context) {
    use egui::viewport::ResizeDirection as D;
    const GRIP: f32 = 6.0;
    if crate::WEB || maximized(ctx) || native_frame(crate::OS) {
        return;
    }

    let s = ctx.screen_rect();
    let edges: [(&str, Rect, D, egui::CursorIcon); 8] = [
        (
            "n",
            Rect::from_min_max(
                s.left_top() + Vec2::new(GRIP, 0.0),
                Pos2::new(s.right() - GRIP, s.top() + GRIP),
            ),
            D::North,
            egui::CursorIcon::ResizeNorth,
        ),
        (
            "s",
            Rect::from_min_max(
                Pos2::new(s.left() + GRIP, s.bottom() - GRIP),
                s.right_bottom() - Vec2::new(GRIP, 0.0),
            ),
            D::South,
            egui::CursorIcon::ResizeSouth,
        ),
        (
            "w",
            Rect::from_min_max(
                Pos2::new(s.left(), s.top() + GRIP),
                Pos2::new(s.left() + GRIP, s.bottom() - GRIP),
            ),
            D::West,
            egui::CursorIcon::ResizeWest,
        ),
        (
            "e",
            Rect::from_min_max(
                Pos2::new(s.right() - GRIP, s.top() + GRIP),
                Pos2::new(s.right(), s.bottom() - GRIP),
            ),
            D::East,
            egui::CursorIcon::ResizeEast,
        ),
        (
            "nw",
            Rect::from_min_size(s.left_top(), Vec2::splat(GRIP)),
            D::NorthWest,
            egui::CursorIcon::ResizeNorthWest,
        ),
        (
            "ne",
            Rect::from_min_size(Pos2::new(s.right() - GRIP, s.top()), Vec2::splat(GRIP)),
            D::NorthEast,
            egui::CursorIcon::ResizeNorthEast,
        ),
        (
            "sw",
            Rect::from_min_size(Pos2::new(s.left(), s.bottom() - GRIP), Vec2::splat(GRIP)),
            D::SouthWest,
            egui::CursorIcon::ResizeSouthWest,
        ),
        (
            "se",
            Rect::from_min_size(
                Pos2::new(s.right() - GRIP, s.bottom() - GRIP),
                Vec2::splat(GRIP),
            ),
            D::SouthEast,
            egui::CursorIcon::ResizeSouthEast,
        ),
    ];

    egui::Area::new(egui::Id::new("ncf-resize"))
        .order(egui::Order::Foreground)
        .fixed_pos(s.min)
        .interactable(true)
        .sense(Sense::hover())
        .show(ctx, |ui| {
            for (name, rect, dir, cursor) in edges {
                let r = ui.interact(
                    rect,
                    egui::Id::new(("ncf-resize", name)),
                    Sense { click: true, drag: true, focusable: false },
                );
                if r.hovered() || r.dragged() {
                    ui.ctx().set_cursor_icon(cursor);
                }
                if r.drag_started() {
                    ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(dir));
                }
            }
        });
}
