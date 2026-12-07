// generated from tokens/ncf.toml by ncf tokens here---

use eframe::egui::Color32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowLayer {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color32,
}

pub type Shadow = [ShadowLayer; 2];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadows {
    pub rest: Shadow,
    pub float: Shadow,
    pub lift: Shadow,
    pub win: Shadow,
    pub btn: Shadow,
    pub seg: Shadow,
    pub page: Shadow,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub void: Color32,
    pub deep: Color32,
    pub panel: Color32,
    pub panel_2: Color32,
    pub sunken: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub text: Color32,
    pub text_2: Color32,
    pub text_3: Color32,
    pub ink: Color32,
    pub signal: Color32,
    pub signal_hi: Color32,
    pub signal_deep: Color32,
    pub signal_soft: Color32,
    pub signal_soft_hi: Color32,
    pub chrome: Color32,
    pub chrome_hi: Color32,
    pub chrome_lo: Color32,
    pub chrome_shade: Color32,
    pub danger: Color32,
    pub danger_hi: Color32,
    pub warn: Color32,
    pub ok: Color32,
    pub edge: Color32,
    pub guide: Color32,
    pub focus: Color32,
    pub on_danger: Color32,
    pub on_tile: Color32,
    pub glass: Color32,
    pub glass_line: Color32,
    pub shadow: Color32,
    pub shadow_soft: Color32,
    pub wall_a: Color32,
    pub wall_b: Color32,
    pub wall_c: Color32,
    pub glow: Color32,
    pub wall_from: Color32,
    pub wall_to: Color32,
    pub hover: Color32,
    pub nav_on: Color32,
    pub nav_on_text: Color32,
    pub seg_on: Color32,
    pub menu_bg: Color32,
    pub field: Color32,
    pub titlebar: Color32,
    pub side_bg: Color32,
    pub toolbar_bg: Color32,
    pub stage: Color32,
    pub lane_bg: Color32,
    pub win_line: Color32,
    pub switch_off: Color32,
    pub control_line: Color32,
    pub tooltip: Color32,
    pub tooltip_text: Color32,
    pub toast_bg: Color32,
    pub toast_text: Color32,
    pub toast_ok: Color32,
    pub scrim: Color32,
    pub danger_soft: Color32,
    pub ok_text: Color32,
    pub ok_soft: Color32,
    pub info_soft: Color32,
    pub info_text: Color32,
    pub paper: Color32,
    pub paper_text: Color32,
    pub paper_text_2: Color32,
    pub groups: [Color32; 6],
    pub brights: [Color32; 6],
    pub tag_soft: [Color32; 3],
    pub tag_text: [Color32; 3],
    pub avatars: [Color32; 4],
    pub mesh: [Color32; 5],
    pub cover_base: [Color32; 3],
    pub cover_a: [Color32; 3],
    pub cover_b: [Color32; 3],
    pub mark: [Color32; 3],
    pub shadows: Shadows,
}

impl Colors {
    pub fn named(&self) -> [(&'static str, Color32); 67] {
        [
            ("void", self.void),
            ("deep", self.deep),
            ("panel", self.panel),
            ("panel-2", self.panel_2),
            ("sunken", self.sunken),
            ("line", self.line),
            ("line-strong", self.line_strong),
            ("text", self.text),
            ("text-2", self.text_2),
            ("text-3", self.text_3),
            ("ink", self.ink),
            ("signal", self.signal),
            ("signal-hi", self.signal_hi),
            ("signal-deep", self.signal_deep),
            ("signal-soft", self.signal_soft),
            ("signal-soft-hi", self.signal_soft_hi),
            ("chrome", self.chrome),
            ("chrome-hi", self.chrome_hi),
            ("chrome-lo", self.chrome_lo),
            ("chrome-shade", self.chrome_shade),
            ("danger", self.danger),
            ("danger-hi", self.danger_hi),
            ("warn", self.warn),
            ("ok", self.ok),
            ("edge", self.edge),
            ("guide", self.guide),
            ("focus", self.focus),
            ("on-danger", self.on_danger),
            ("on-tile", self.on_tile),
            ("glass", self.glass),
            ("glass-line", self.glass_line),
            ("shadow", self.shadow),
            ("shadow-soft", self.shadow_soft),
            ("wall-a", self.wall_a),
            ("wall-b", self.wall_b),
            ("wall-c", self.wall_c),
            ("glow", self.glow),
            ("wall-from", self.wall_from),
            ("wall-to", self.wall_to),
            ("hover", self.hover),
            ("nav-on", self.nav_on),
            ("nav-on-text", self.nav_on_text),
            ("seg-on", self.seg_on),
            ("menu-bg", self.menu_bg),
            ("field", self.field),
            ("titlebar", self.titlebar),
            ("side-bg", self.side_bg),
            ("toolbar-bg", self.toolbar_bg),
            ("stage", self.stage),
            ("lane-bg", self.lane_bg),
            ("win-line", self.win_line),
            ("switch-off", self.switch_off),
            ("control-line", self.control_line),
            ("tooltip", self.tooltip),
            ("tooltip-text", self.tooltip_text),
            ("toast-bg", self.toast_bg),
            ("toast-text", self.toast_text),
            ("toast-ok", self.toast_ok),
            ("scrim", self.scrim),
            ("danger-soft", self.danger_soft),
            ("ok-text", self.ok_text),
            ("ok-soft", self.ok_soft),
            ("info-soft", self.info_soft),
            ("info-text", self.info_text),
            ("paper", self.paper),
            ("paper-text", self.paper_text),
            ("paper-text-2", self.paper_text_2),
        ]
    }
}

pub const DARK: Colors = Colors {
    void: Color32::from_rgb(9, 9, 11),
    deep: Color32::from_rgb(17, 17, 19),
    panel: Color32::from_rgb(17, 17, 19),
    panel_2: Color32::from_rgb(24, 24, 27),
    sunken: Color32::from_rgb(12, 12, 14),
    line: Color32::from_rgb(35, 35, 39),
    line_strong: Color32::from_rgb(52, 52, 58),
    text: Color32::from_rgb(250, 250, 250),
    text_2: Color32::from_rgb(161, 161, 170),
    text_3: Color32::from_rgb(139, 139, 148),
    ink: Color32::from_rgb(9, 9, 11),
    signal: Color32::from_rgb(250, 250, 250),
    signal_hi: Color32::from_rgb(250, 250, 250),
    signal_deep: Color32::from_rgb(255, 255, 255),
    signal_soft: Color32::from_rgba_premultiplied(20, 20, 20, 20),
    signal_soft_hi: Color32::from_rgba_premultiplied(36, 36, 36, 36),
    chrome: Color32::from_rgb(212, 212, 216),
    chrome_hi: Color32::from_rgb(250, 250, 250),
    chrome_lo: Color32::from_rgb(139, 139, 148),
    chrome_shade: Color32::from_rgb(139, 139, 148),
    danger: Color32::from_rgb(216, 60, 70),
    danger_hi: Color32::from_rgb(255, 146, 149),
    warn: Color32::from_rgb(255, 213, 126),
    ok: Color32::from_rgb(61, 214, 140),
    edge: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    guide: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    focus: Color32::from_rgb(157, 140, 255),
    on_danger: Color32::from_rgb(255, 255, 255),
    on_tile: Color32::from_rgb(250, 250, 250),
    glass: Color32::from_rgb(24, 24, 27),
    glass_line: Color32::from_rgb(52, 52, 58),
    shadow: Color32::from_rgba_premultiplied(0, 0, 0, 153),
    shadow_soft: Color32::from_rgba_premultiplied(0, 0, 0, 115),
    wall_a: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    wall_b: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    wall_c: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    glow: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    wall_from: Color32::from_rgb(9, 9, 11),
    wall_to: Color32::from_rgb(9, 9, 11),
    hover: Color32::from_rgb(12, 12, 14),
    nav_on: Color32::from_rgba_premultiplied(20, 20, 20, 20),
    nav_on_text: Color32::from_rgb(255, 255, 255),
    seg_on: Color32::from_rgb(24, 24, 27),
    menu_bg: Color32::from_rgb(24, 24, 27),
    field: Color32::from_rgb(12, 12, 14),
    titlebar: Color32::from_rgb(9, 9, 11),
    side_bg: Color32::from_rgb(9, 9, 11),
    toolbar_bg: Color32::from_rgb(9, 9, 11),
    stage: Color32::from_rgb(9, 9, 11),
    lane_bg: Color32::from_rgb(12, 12, 14),
    win_line: Color32::from_rgb(35, 35, 39),
    switch_off: Color32::from_rgb(100, 100, 106),
    control_line: Color32::from_rgb(100, 100, 106),
    tooltip: Color32::from_rgb(250, 250, 250),
    tooltip_text: Color32::from_rgb(9, 9, 11),
    toast_bg: Color32::from_rgb(250, 250, 250),
    toast_text: Color32::from_rgb(9, 9, 11),
    toast_ok: Color32::from_rgb(34, 152, 95),
    scrim: Color32::from_rgba_premultiplied(0, 0, 0, 140),
    danger_soft: Color32::from_rgba_premultiplied(37, 12, 12, 41),
    ok_text: Color32::from_rgb(116, 232, 180),
    ok_soft: Color32::from_rgba_premultiplied(9, 30, 20, 36),
    info_soft: Color32::from_rgba_premultiplied(15, 25, 43, 43),
    info_text: Color32::from_rgb(164, 196, 255),
    paper: Color32::from_rgb(17, 17, 19),
    paper_text: Color32::from_rgb(250, 250, 250),
    paper_text_2: Color32::from_rgb(161, 161, 170),
    groups: [
        Color32::from_rgb(255, 92, 158),
        Color32::from_rgb(157, 140, 255),
        Color32::from_rgb(255, 138, 92),
        Color32::from_rgb(88, 166, 255),
        Color32::from_rgb(61, 214, 140),
        Color32::from_rgb(255, 213, 126),
    ],
    brights: [
        Color32::from_rgb(39, 36, 61),
        Color32::from_rgb(53, 44, 26),
        Color32::from_rgb(53, 32, 30),
        Color32::from_rgb(29, 40, 59),
        Color32::from_rgb(23, 45, 36),
        Color32::from_rgb(53, 24, 37),
    ],
    tag_soft: [
        Color32::from_rgba_premultiplied(25, 22, 46, 46),
        Color32::from_rgba_premultiplied(38, 29, 10, 38),
        Color32::from_rgba_premultiplied(38, 18, 13, 38),
    ],
    tag_text: [
        Color32::from_rgb(189, 179, 255),
        Color32::from_rgb(255, 213, 126),
        Color32::from_rgb(255, 171, 149),
    ],
    avatars: [
        Color32::from_rgb(110, 86, 255),
        Color32::from_rgb(201, 59, 96),
        Color32::from_rgb(20, 120, 176),
        Color32::from_rgb(176, 84, 26),
    ],
    mesh: [
        Color32::from_rgb(20, 11, 38),
        Color32::from_rgb(255, 95, 61),
        Color32::from_rgb(178, 60, 255),
        Color32::from_rgb(47, 107, 255),
        Color32::from_rgb(255, 61, 139),
    ],
    cover_base: [
        Color32::from_rgb(47, 107, 255),
        Color32::from_rgb(27, 16, 51),
        Color32::from_rgb(11, 27, 51),
    ],
    cover_a: [
        Color32::from_rgb(255, 106, 61),
        Color32::from_rgb(255, 61, 139),
        Color32::from_rgb(34, 211, 166),
    ],
    cover_b: [
        Color32::from_rgb(168, 85, 247),
        Color32::from_rgb(47, 107, 255),
        Color32::from_rgb(47, 107, 255),
    ],
    mark: [
        Color32::from_rgb(168, 85, 247),
        Color32::from_rgb(255, 106, 61),
        Color32::from_rgb(47, 107, 255),
    ],
    shadows: Shadows {
        rest: [ShadowLayer { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 77) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        float: [ShadowLayer { x: 0.0, y: 12.0, blur: 30.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 115) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        lift: [ShadowLayer { x: 0.0, y: 24.0, blur: 70.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 153) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        win: [ShadowLayer { x: 0.0, y: 30.0, blur: 80.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 128) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        btn: [ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: Color32::from_rgba_premultiplied(26, 26, 26, 26) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        seg: [ShadowLayer { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 102) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        page: [ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 102) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
    },
};

pub const LIGHT: Colors = Colors {
    void: Color32::from_rgb(244, 244, 245),
    deep: Color32::from_rgb(255, 255, 255),
    panel: Color32::from_rgb(255, 255, 255),
    panel_2: Color32::from_rgb(255, 255, 255),
    sunken: Color32::from_rgb(244, 244, 245),
    line: Color32::from_rgb(228, 228, 231),
    line_strong: Color32::from_rgb(212, 212, 216),
    text: Color32::from_rgb(9, 9, 11),
    text_2: Color32::from_rgb(82, 82, 91),
    text_3: Color32::from_rgb(98, 98, 106),
    ink: Color32::from_rgb(250, 250, 250),
    signal: Color32::from_rgb(9, 9, 11),
    signal_hi: Color32::from_rgb(9, 9, 11),
    signal_deep: Color32::from_rgb(39, 39, 42),
    signal_soft: Color32::from_rgb(244, 244, 245),
    signal_soft_hi: Color32::from_rgb(228, 228, 231),
    chrome: Color32::from_rgb(39, 39, 42),
    chrome_hi: Color32::from_rgb(9, 9, 11),
    chrome_lo: Color32::from_rgb(98, 98, 106),
    chrome_shade: Color32::from_rgb(9, 9, 11),
    danger: Color32::from_rgb(214, 51, 57),
    danger_hi: Color32::from_rgb(176, 34, 42),
    warn: Color32::from_rgb(125, 83, 0),
    ok: Color32::from_rgb(34, 152, 95),
    edge: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    guide: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    focus: Color32::from_rgb(110, 86, 255),
    on_danger: Color32::from_rgb(255, 255, 255),
    on_tile: Color32::from_rgb(9, 9, 11),
    glass: Color32::from_rgb(255, 255, 255),
    glass_line: Color32::from_rgb(212, 212, 216),
    shadow: Color32::from_rgba_premultiplied(4, 5, 9, 56),
    shadow_soft: Color32::from_rgba_premultiplied(2, 3, 5, 31),
    wall_a: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    wall_b: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    wall_c: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    glow: Color32::from_rgba_premultiplied(0, 0, 0, 0),
    wall_from: Color32::from_rgb(244, 244, 245),
    wall_to: Color32::from_rgb(244, 244, 245),
    hover: Color32::from_rgb(244, 244, 245),
    nav_on: Color32::from_rgb(244, 244, 245),
    nav_on_text: Color32::from_rgb(9, 9, 11),
    seg_on: Color32::from_rgb(255, 255, 255),
    menu_bg: Color32::from_rgb(255, 255, 255),
    field: Color32::from_rgb(255, 255, 255),
    titlebar: Color32::from_rgb(250, 250, 250),
    side_bg: Color32::from_rgb(250, 250, 250),
    toolbar_bg: Color32::from_rgb(255, 255, 255),
    stage: Color32::from_rgb(255, 255, 255),
    lane_bg: Color32::from_rgb(244, 244, 245),
    win_line: Color32::from_rgb(228, 228, 231),
    switch_off: Color32::from_rgb(141, 141, 145),
    control_line: Color32::from_rgb(141, 141, 145),
    tooltip: Color32::from_rgb(9, 9, 11),
    tooltip_text: Color32::from_rgb(244, 244, 245),
    toast_bg: Color32::from_rgb(9, 9, 11),
    toast_text: Color32::from_rgb(244, 244, 245),
    toast_ok: Color32::from_rgb(61, 214, 140),
    scrim: Color32::from_rgba_premultiplied(5, 6, 8, 82),
    danger_soft: Color32::from_rgb(253, 236, 236),
    ok_text: Color32::from_rgb(26, 113, 72),
    ok_soft: Color32::from_rgb(227, 245, 236),
    info_soft: Color32::from_rgb(231, 239, 255),
    info_text: Color32::from_rgb(33, 72, 184),
    paper: Color32::from_rgb(255, 255, 255),
    paper_text: Color32::from_rgb(23, 24, 28),
    paper_text_2: Color32::from_rgb(90, 96, 108),
    groups: [
        Color32::from_rgb(255, 61, 139),
        Color32::from_rgb(110, 86, 255),
        Color32::from_rgb(232, 85, 42),
        Color32::from_rgb(20, 120, 176),
        Color32::from_rgb(26, 113, 72),
        Color32::from_rgb(125, 83, 0),
    ],
    brights: [
        Color32::from_rgb(238, 235, 255),
        Color32::from_rgb(255, 243, 214),
        Color32::from_rgb(255, 232, 225),
        Color32::from_rgb(231, 239, 255),
        Color32::from_rgb(227, 245, 236),
        Color32::from_rgb(255, 228, 239),
    ],
    tag_soft: [
        Color32::from_rgb(238, 235, 255),
        Color32::from_rgb(255, 243, 214),
        Color32::from_rgb(255, 232, 225),
    ],
    tag_text: [
        Color32::from_rgb(76, 63, 196),
        Color32::from_rgb(125, 83, 0),
        Color32::from_rgb(166, 58, 26),
    ],
    avatars: [
        Color32::from_rgb(110, 86, 255),
        Color32::from_rgb(201, 59, 96),
        Color32::from_rgb(20, 120, 176),
        Color32::from_rgb(176, 84, 26),
    ],
    mesh: [
        Color32::from_rgb(27, 16, 51),
        Color32::from_rgb(255, 106, 61),
        Color32::from_rgb(168, 85, 247),
        Color32::from_rgb(47, 107, 255),
        Color32::from_rgb(255, 61, 139),
    ],
    cover_base: [
        Color32::from_rgb(47, 107, 255),
        Color32::from_rgb(27, 16, 51),
        Color32::from_rgb(11, 27, 51),
    ],
    cover_a: [
        Color32::from_rgb(255, 106, 61),
        Color32::from_rgb(255, 61, 139),
        Color32::from_rgb(34, 211, 166),
    ],
    cover_b: [
        Color32::from_rgb(168, 85, 247),
        Color32::from_rgb(47, 107, 255),
        Color32::from_rgb(47, 107, 255),
    ],
    mark: [
        Color32::from_rgb(168, 85, 247),
        Color32::from_rgb(255, 106, 61),
        Color32::from_rgb(47, 107, 255),
    ],
    shadows: Shadows {
        rest: [ShadowLayer { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: Color32::from_rgba_premultiplied(1, 1, 2, 13) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        float: [ShadowLayer { x: 0.0, y: 10.0, blur: 30.0, spread: 0.0, color: Color32::from_rgba_premultiplied(2, 3, 5, 31) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        lift: [ShadowLayer { x: 0.0, y: 24.0, blur: 70.0, spread: 0.0, color: Color32::from_rgba_premultiplied(4, 5, 9, 56) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        win: [ShadowLayer { x: 0.0, y: 30.0, blur: 80.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 20) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        btn: [ShadowLayer { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 51) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Color32::from_rgba_premultiplied(0, 0, 0, 0) }],
        seg: [ShadowLayer { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: Color32::from_rgba_premultiplied(2, 2, 4, 26) }, ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: Color32::from_rgba_premultiplied(1, 1, 2, 10) }],
        page: [ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Color32::from_rgba_premultiplied(1, 2, 3, 18) }, ShadowLayer { x: 0.0, y: 12.0, blur: 32.0, spread: 0.0, color: Color32::from_rgba_premultiplied(1, 1, 2, 15) }],
    },
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontRole {
    pub family: &'static str,
    pub weight: u16,
    pub stretch: u16,
    pub tracking: f32,
    pub upper: bool,
}

pub const FONT_DISPLAY: FontRole = FontRole { family: "Mona Sans", weight: 700, stretch: 112, tracking: -0.035, upper: false };
pub const FONT_HEADING: FontRole = FontRole { family: "Mona Sans", weight: 700, stretch: 108, tracking: 0.0, upper: false };
pub const FONT_UI: FontRole = FontRole { family: "Mona Sans", weight: 600, stretch: 100, tracking: 0.0, upper: false };
pub const FONT_BODY: FontRole = FontRole { family: "Mona Sans", weight: 400, stretch: 100, tracking: 0.0, upper: false };
pub const FONT_HUD: FontRole = FontRole { family: "Mona Sans", weight: 500, stretch: 100, tracking: 0.0, upper: false };

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub size: f32,
    pub line: f32,
    pub weight: u16,
    pub width: u16,
    pub tracking: f32,
    pub upper: bool,
}

pub const TYPE_HERO: TypeStyle = TypeStyle { size: 46.0, line: 1.1, weight: 700, width: 112, tracking: -0.035, upper: false };
pub const TYPE_TITLE: TypeStyle = TypeStyle { size: 34.0, line: 1.1, weight: 700, width: 115, tracking: -0.02, upper: false };
pub const TYPE_NUMBER: TypeStyle = TypeStyle { size: 40.0, line: 1.0, weight: 700, width: 112, tracking: -0.04, upper: false };
pub const TYPE_TILE_TITLE: TypeStyle = TypeStyle { size: 24.0, line: 1.2, weight: 700, width: 108, tracking: 0.0, upper: false };
pub const TYPE_DIALOG: TypeStyle = TypeStyle { size: 18.0, line: 1.2, weight: 700, width: 108, tracking: 0.0, upper: false };
pub const TYPE_SECTION: TypeStyle = TypeStyle { size: 17.0, line: 1.2, weight: 700, width: 108, tracking: 0.0, upper: false };
pub const TYPE_HEADING: TypeStyle = TypeStyle { size: 16.0, line: 1.2, weight: 700, width: 108, tracking: 0.0, upper: false };
pub const TYPE_LANE: TypeStyle = TypeStyle { size: 14.0, line: 1.2, weight: 700, width: 108, tracking: 0.0, upper: false };
pub const TYPE_BODY: TypeStyle = TypeStyle { size: 14.0, line: 1.5, weight: 400, width: 100, tracking: 0.0, upper: false };
pub const TYPE_BUTTON: TypeStyle = TypeStyle { size: 14.0, line: 1.2, weight: 600, width: 100, tracking: 0.0, upper: false };
pub const TYPE_BUTTON_SM: TypeStyle = TypeStyle { size: 13.0, line: 1.2, weight: 600, width: 100, tracking: 0.0, upper: false };
pub const TYPE_BUTTON_LG: TypeStyle = TypeStyle { size: 15.0, line: 1.2, weight: 600, width: 100, tracking: 0.0, upper: false };
pub const TYPE_MENU: TypeStyle = TypeStyle { size: 13.0, line: 1.4, weight: 500, width: 100, tracking: 0.0, upper: false };
pub const TYPE_LABEL: TypeStyle = TypeStyle { size: 13.0, line: 1.3, weight: 600, width: 100, tracking: 0.0, upper: false };
pub const TYPE_CHIP: TypeStyle = TypeStyle { size: 12.0, line: 1.2, weight: 600, width: 100, tracking: 0.0, upper: false };
pub const TYPE_CAPTION: TypeStyle = TypeStyle { size: 12.0, line: 1.4, weight: 400, width: 100, tracking: 0.0, upper: false };
pub const TYPE_EYEBROW: TypeStyle = TypeStyle { size: 12.0, line: 1.2, weight: 600, width: 100, tracking: 0.04, upper: true };
pub const TYPE_GROUP: TypeStyle = TypeStyle { size: 11.0, line: 1.2, weight: 600, width: 100, tracking: 0.06, upper: true };
pub const TYPE_TAG: TypeStyle = TypeStyle { size: 11.0, line: 1.2, weight: 600, width: 100, tracking: 0.0, upper: false };
pub const TYPE_KBD: TypeStyle = TypeStyle { size: 11.0, line: 1.0, weight: 500, width: 100, tracking: 0.0, upper: false };

pub const SIZE_BODY: f32 = 14.0;
pub const SIZE_CAPTION: f32 = 12.0;
pub const SIZE_HEADING: f32 = 16.0;
pub const SIZE_LABEL: f32 = 12.0;
pub const SIZE_MICRO: f32 = 11.0;
pub const SIZE_SMALL: f32 = 13.0;
pub const SIZE_TITLE: f32 = 34.0;

pub const SPACE_1: f32 = 4.0;
pub const SPACE_12: f32 = 48.0;
pub const SPACE_16: f32 = 64.0;
pub const SPACE_2: f32 = 8.0;
pub const SPACE_24: f32 = 96.0;
pub const SPACE_3: f32 = 12.0;
pub const SPACE_32: f32 = 128.0;
pub const SPACE_4: f32 = 16.0;
pub const SPACE_6: f32 = 24.0;
pub const SPACE_8: f32 = 32.0;

pub const RADIUS_XS: f32 = 8.0;
pub const RADIUS_SM: f32 = 10.0;
pub const RADIUS_MD: f32 = 12.0;
pub const RADIUS_LG: f32 = 18.0;
pub const RADIUS_XL: f32 = 22.0;
pub const RADIUS_PILL: f32 = 999.0;
pub const RADIUS: f32 = RADIUS_SM;

pub const LAYOUT_CONTROL_H: f32 = 38.0;
pub const LAYOUT_CONTROL_LG_H: f32 = 46.0;
pub const LAYOUT_CONTROL_SM_H: f32 = 32.0;
pub const LAYOUT_DIALOG_PAD: f32 = 20.0;
pub const LAYOUT_DIALOG_SM_W: f32 = 420.0;
pub const LAYOUT_DIALOG_W: f32 = 680.0;
pub const LAYOUT_FIELD_COL: f32 = 220.0;
pub const LAYOUT_GRID_GAP: f32 = 18.0;
pub const LAYOUT_HERO_MIN: f32 = 250.0;
pub const LAYOUT_HERO_PAD: f32 = 34.0;
pub const LAYOUT_HOME_PAD: f32 = 28.0;
pub const LAYOUT_INSPECTOR_HIDE_BELOW: f32 = 1080.0;
pub const LAYOUT_INSPECTOR_PAD: f32 = 14.0;
pub const LAYOUT_INSPECTOR_W: f32 = 300.0;
pub const LAYOUT_LANE_MIN: f32 = 220.0;
pub const LAYOUT_MARK: f32 = 22.0;
pub const LAYOUT_MARK_RADIUS: f32 = 7.0;
pub const LAYOUT_MENU_ITEM_H: f32 = 34.0;
pub const LAYOUT_MENU_W: f32 = 230.0;
pub const LAYOUT_NAV_H: f32 = 38.0;
pub const LAYOUT_PALETTE_W: f32 = 620.0;
pub const LAYOUT_ROW_PAD: f32 = 10.0;
pub const LAYOUT_SEARCH_H: f32 = 34.0;
pub const LAYOUT_SEARCH_W: f32 = 380.0;
pub const LAYOUT_SETTINGS_ROW_PAD: f32 = 14.0;
pub const LAYOUT_SIDE_PAD_X: f32 = 12.0;
pub const LAYOUT_SIDE_PAD_Y: f32 = 14.0;
pub const LAYOUT_SIDE_W: f32 = 232.0;
pub const LAYOUT_STATUS_H: f32 = 38.0;
pub const LAYOUT_TILE_GAP: f32 = 10.0;
pub const LAYOUT_TILE_PAD: f32 = 22.0;
pub const LAYOUT_TITLEBAR_H: f32 = 52.0;
pub const LAYOUT_TITLEBAR_PAD: f32 = 14.0;
pub const LAYOUT_TOOLBAR_PAD_X: f32 = 16.0;
pub const LAYOUT_TOOLBAR_PAD_Y: f32 = 10.0;

pub const WALL_A: [f32; 5] = [0.0, 0.0, 0.55, 0.85, 0.62];
pub const WALL_B: [f32; 5] = [0.88, 0.06, 0.4, 0.5, 0.6];
pub const WALL_C: [f32; 5] = [1.0, 1.0, 0.55, 0.8, 0.62];
pub const GLOW: [f32; 5] = [0.0, 0.0, 0.75, 0.75, 0.7];
pub const LINE: f32 = 1.0;
pub const FOCUS_RING: f32 = 2.0;
pub const FOCUS_OFFSET: f32 = 2.0;
pub const GUTTER_NARROW: f32 = 20.0;
pub const GUTTER_WIDE: f32 = 40.0;
pub const COLUMNS: usize = 6;

pub const MOTION_BASE: f32 = 0.2;
pub const MOTION_BLINK: f32 = 1.1;
pub const MOTION_FAST: f32 = 0.1;
pub const MOTION_HOVER: f32 = 0.15;
pub const MOTION_PRESS: f32 = 0.1;
pub const MOTION_QUICK: f32 = 0.15;
pub const MOTION_SLOW: f32 = 0.3;
pub const MOTION_SPIN: f32 = 0.8;
pub const MOTION_TOAST_IN: f32 = 0.2;
pub const MOTION_TOAST_OUT: f32 = 0.3;
pub const EASE_OUT: [f32; 4] = [0.16, 1.0, 0.3, 1.0];
pub const EASE_IN: [f32; 4] = [0.7, 0.0, 0.84, 0.0];

pub const BRAND: &str = "NativeCompute";
pub const BRAND_URL: &str = "https://nativecompute.net";
