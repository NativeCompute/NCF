use std::fmt::Write;

pub const COLOR_NAMES: &[&str] = &[
    "void", "deep", "panel", "panel_2", "sunken", "line", "line_strong", "text", "text_2", "text_3", "ink",
    "signal", "signal_hi", "signal_deep", "signal_soft", "signal_soft_hi", "chrome", "chrome_hi", "chrome_lo", "chrome_shade",
    "danger", "danger_hi", "warn", "ok", "edge", "guide", "focus", "on_danger", "on_tile", "glass", "glass_line", "shadow",
    "shadow_soft", "wall_a", "wall_b", "wall_c", "glow", "wall_from", "wall_to",
    "hover", "nav_on", "nav_on_text", "seg_on", "menu_bg", "field", "titlebar", "side_bg", "toolbar_bg", "stage", "lane_bg",
    "win_line", "switch_off", "control_line", "tooltip", "tooltip_text", "toast_bg", "toast_text", "toast_ok", "scrim", "danger_soft",
    "ok_text", "ok_soft", "info_soft", "info_text", "paper", "paper_text", "paper_text_2",
];

pub const LISTS: [(&str, usize); 10] = [
    ("groups", 6),
    ("brights", 6),
    ("tag_soft", 3),
    ("tag_text", 3),
    ("avatars", 4),
    ("mesh", 5),
    ("cover_base", 3),
    ("cover_a", 3),
    ("cover_b", 3),
    ("mark", 3),
];

pub const BRIGHT_NAMES: [&str; 6] = ["coral", "lilac", "sun", "sky", "mint", "rose"];

pub const RADII: [&str; 6] = ["xs", "sm", "md", "lg", "xl", "pill"];
pub const SHADOWS: [&str; 7] = ["rest", "float", "lift", "win", "btn", "seg", "page"];
pub const SHADOW_LAYERS: usize = 2;
pub const WALLS: [&str; 4] = ["a", "b", "c", "glow"];

pub const FONT_ROLES: [&str; 5] = ["display", "heading", "ui", "body", "hud"];

pub const TYPES: [&str; 20] = [
    "hero", "title", "number", "tile_title", "dialog", "section", "heading", "lane", "body", "button", "button_sm", "button_lg", "menu",
    "label", "chip", "caption", "eyebrow", "group", "tag", "kbd",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

pub fn hex(s: &str) -> Result<Rgba, String> {
    let h = s.trim().trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).map_err(|e| format!("{s}: {e}"));
    match h.len() {
        6 => Ok(Rgba(byte(0)?, byte(2)?, byte(4)?, 255)),
        8 => Ok(Rgba(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
        _ => Err(format!("{s}: a colour is #rrggbb or #rrggbbaa")),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub x: f64,
    pub y: f64,
    pub blur: f64,
    pub spread: f64,
    pub color: Rgba,
}

pub fn layers(s: &str) -> Result<Vec<Layer>, String> {
    let mut out = Vec::new();
    for part in s.split(',') {
        let bits: Vec<&str> = part.split_whitespace().collect();
        if bits.len() != 5 {
            return Err(format!("{s}: a shadow layer is x y blur spread #colour"));
        }
        let n = |i: usize| bits[i].parse::<f64>().map_err(|e| format!("{s}: {e}"));
        out.push(Layer { x: n(0)?, y: n(1)?, blur: n(2)?, spread: n(3)?, color: hex(bits[4])? });
    }
    if out.is_empty() || out.len() > SHADOW_LAYERS {
        return Err(format!("{s}: a shadow has one or two layers"));
    }
    Ok(out)
}

pub struct Tokens(pub toml::Value);

impl Tokens {
    pub fn load(text: &str) -> Result<Tokens, String> {
        text.parse::<toml::Value>().map(Tokens).map_err(|e| e.to_string())
    }

    fn get(&self, path: &str) -> Result<&toml::Value, String> {
        let mut v = &self.0;
        for part in path.split('.') {
            v = v.get(part).ok_or_else(|| format!("tokens: {path} is missing"))?;
        }
        Ok(v)
    }

    fn str(&self, path: &str) -> Result<String, String> {
        self.get(path)?.as_str().map(str::to_string).ok_or_else(|| format!("tokens: {path} is not text"))
    }

    fn num(&self, path: &str) -> Result<f64, String> {
        let v = self.get(path)?;
        v.as_float()
            .or_else(|| v.as_integer().map(|i| i as f64))
            .ok_or_else(|| format!("tokens: {path} is not a number"))
    }

    fn table(&self, path: &str) -> Result<Vec<(String, toml::Value)>, String> {
        let t = self.get(path)?.as_table().ok_or_else(|| format!("tokens: {path} is not a table"))?;
        Ok(t.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
    }

    pub fn color(&self, cast: &str, name: &str) -> Result<Rgba, String> {
        hex(&self.str(&format!("color.{cast}.{name}"))?)
    }

    pub fn groups(&self, cast: &str) -> Result<Vec<Rgba>, String> {
        self.list(cast, "groups")
    }

    pub fn brights(&self, cast: &str) -> Result<Vec<Rgba>, String> {
        self.list(cast, "brights")
    }

    pub fn shadow(&self, cast: &str, name: &str) -> Result<Vec<Layer>, String> {
        layers(&self.str(&format!("shadow.{cast}.{name}"))?)
    }

    pub fn list(&self, cast: &str, name: &str) -> Result<Vec<Rgba>, String> {
        let want = LISTS.iter().find(|(n, _)| *n == name).map(|(_, l)| *l).ok_or_else(|| format!("tokens: {name} is not a colour list"))?;
        let list = self
            .get(&format!("color.{cast}.{name}"))?
            .as_array()
            .ok_or_else(|| format!("tokens: color.{cast}.{name} is not a list"))?;
        let out: Vec<Rgba> = list
            .iter()
            .map(|v| v.as_str().ok_or(format!("tokens: a {name} colour is not text")).and_then(hex))
            .collect::<Result<_, _>>()?;
        if out.len() != want {
            return Err(format!("tokens: color.{cast}.{name} needs {want} colours"));
        }
        Ok(out)
    }

    pub fn type_style(&self, name: &str) -> Result<TypeRow, String> {
        let k = |f: &str| format!("type.{name}.{f}");
        let case = self.str(&k("case"))?;
        if case != "none" && case != "upper" {
            return Err(format!("tokens: {} is {case}, not none or upper", k("case")));
        }
        Ok(TypeRow {
            size: self.num(&k("size"))?,
            line: self.num(&k("line"))?,
            weight: self.num(&k("weight"))? as u16,
            width: self.num(&k("width"))? as u16,
            tracking: self.num(&k("tracking"))?,
            upper: case == "upper",
        })
    }

    pub fn numbers(&self, path: &str) -> Result<Vec<f64>, String> {
        let arr = self.get(path)?.as_array().ok_or_else(|| format!("tokens: {path} is not a list"))?;
        arr.iter()
            .map(|x| x.as_float().or_else(|| x.as_integer().map(|i| i as f64)).ok_or_else(|| format!("tokens: {path} is not numbers")))
            .collect()
    }

    pub fn radius(&self, name: &str) -> Result<f64, String> {
        self.num(&format!("radius.{name}"))
    }
}

fn premultiplied(c: Rgba) -> [u8; 4] {
    let m = |v: u8| ((v as u32 * c.3 as u32 + 127) / 255) as u8;
    [m(c.0), m(c.1), m(c.2), c.3]
}

fn rust_color(c: Rgba) -> String {
    let [r, g, b, a] = premultiplied(c);
    if a == 255 {
        format!("Color32::from_rgb({r}, {g}, {b})")
    } else {
        format!("Color32::from_rgba_premultiplied({r}, {g}, {b}, {a})")
    }
}

fn css_color(c: Rgba) -> String {
    if c.3 == 255 {
        format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
    } else {
        let a = (c.3 as f64 / 255.0 * 1000.0).round() / 1000.0;
        format!("rgba({}, {}, {}, {})", c.0, c.1, c.2, a)
    }
}

fn rust_layer(l: Layer) -> String {
    format!(
        "ShadowLayer {{ x: {:?}, y: {:?}, blur: {:?}, spread: {:?}, color: {} }}",
        l.x as f32,
        l.y as f32,
        l.blur as f32,
        l.spread as f32,
        rust_color(l.color)
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeRow {
    pub size: f64,
    pub line: f64,
    pub weight: u16,
    pub width: u16,
    pub tracking: f64,
    pub upper: bool,
}

fn upper_snake(s: &str) -> String {
    s.to_ascii_uppercase()
}

pub fn rust(t: &Tokens) -> Result<String, String> {
    let mut o = String::new();
    o.push_str("// generated from tokens/ncf.toml by ncf tokens here---\n\n");
    o.push_str("use eframe::egui::Color32;\n\n");
    o.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct ShadowLayer {\n    pub x: f32,\n    pub y: f32,\n    pub blur: f32,\n    pub spread: f32,\n    pub color: Color32,\n}\n\n");
    writeln!(o, "pub type Shadow = [ShadowLayer; {SHADOW_LAYERS}];\n").unwrap();
    o.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Shadows {\n");
    for k in SHADOWS {
        writeln!(o, "    pub {k}: Shadow,").unwrap();
    }
    o.push_str("}\n\n");
    o.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Colors {\n");
    for n in COLOR_NAMES {
        writeln!(o, "    pub {n}: Color32,").unwrap();
    }
    for (n, len) in LISTS {
        writeln!(o, "    pub {n}: [Color32; {len}],").unwrap();
    }
    o.push_str("    pub shadows: Shadows,\n}\n\n");
    writeln!(o, "impl Colors {{\n    pub fn named(&self) -> [(&'static str, Color32); {}] {{\n        [", COLOR_NAMES.len()).unwrap();
    for n in COLOR_NAMES.iter() {
        writeln!(o, "            ({:?}, self.{n}),", n.replace('_', "-")).unwrap();
    }
    o.push_str("        ]\n    }\n}\n\n");
    for (cast, name) in [("dark", "DARK"), ("light", "LIGHT")] {
        writeln!(o, "pub const {name}: Colors = Colors {{").unwrap();
        for n in COLOR_NAMES {
            writeln!(o, "    {n}: {},", rust_color(t.color(cast, n)?)).unwrap();
        }
        for (n, _) in LISTS {
            let g: Vec<String> = t.list(cast, n)?.into_iter().map(rust_color).collect();
            writeln!(o, "    {n}: [\n        {},\n    ],", g.join(",\n        ")).unwrap();
        }
        o.push_str("    shadows: Shadows {\n");
        for k in SHADOWS {
            let mut l: Vec<String> = t.shadow(cast, k)?.into_iter().map(rust_layer).collect();
            while l.len() < SHADOW_LAYERS {
                l.push(rust_layer(Layer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Rgba(0, 0, 0, 0) }));
            }
            writeln!(o, "        {k}: [{}],", l.join(", ")).unwrap();
        }
        o.push_str("    },\n};\n\n");
    }
    o.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct FontRole {\n    pub family: &'static str,\n    pub weight: u16,\n    pub stretch: u16,\n    pub tracking: f32,\n    pub upper: bool,\n}\n\n");
    for role in FONT_ROLES {
        writeln!(
            o,
            "pub const FONT_{}: FontRole = FontRole {{ family: {:?}, weight: {}, stretch: {}, tracking: {:?}, upper: {} }};",
            upper_snake(role),
            t.str(&format!("font.{role}.family"))?,
            t.num(&format!("font.{role}.weight"))? as u16,
            t.num(&format!("font.{role}.stretch"))? as u16,
            t.num(&format!("font.{role}.tracking"))? as f32,
            t.str(&format!("font.{role}.case"))? == "upper",
        )
        .unwrap();
    }
    o.push('\n');
    o.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct TypeStyle {\n    pub size: f32,\n    pub line: f32,\n    pub weight: u16,\n    pub width: u16,\n    pub tracking: f32,\n    pub upper: bool,\n}\n\n");
    for name in TYPES {
        let s = t.type_style(name)?;
        writeln!(
            o,
            "pub const TYPE_{}: TypeStyle = TypeStyle {{ size: {:?}, line: {:?}, weight: {}, width: {}, tracking: {:?}, upper: {} }};",
            upper_snake(name),
            s.size as f32,
            s.line as f32,
            s.weight,
            s.width,
            s.tracking as f32,
            s.upper,
        )
        .unwrap();
    }
    o.push('\n');
    for (k, v) in t.table("size.app")? {
        let n = v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).ok_or("tokens: size.app is not numbers")?;
        writeln!(o, "pub const SIZE_{}: f32 = {:?};", upper_snake(&k), n as f32).unwrap();
    }
    o.push('\n');
    for (k, v) in t.table("space")? {
        let n = v.as_integer().ok_or("tokens: space is not whole numbers")?;
        writeln!(o, "pub const SPACE_{}: f32 = {:?};", upper_snake(k.trim_start_matches('s')), n as f32).unwrap();
    }
    o.push('\n');
    for r in RADII {
        writeln!(o, "pub const RADIUS_{}: f32 = {:?};", upper_snake(r), t.radius(r)? as f32).unwrap();
    }
    o.push_str("pub const RADIUS: f32 = RADIUS_SM;\n\n");
    for (k, v) in t.table("layout")? {
        let n = v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).ok_or("tokens: layout is not numbers")?;
        writeln!(o, "pub const LAYOUT_{}: f32 = {:?};", upper_snake(&k), n as f32).unwrap();
    }
    o.push('\n');
    for k in WALLS {
        let v = t.numbers(&format!("wallpaper.{k}"))?;
        if v.len() != 5 {
            return Err(format!("tokens: wallpaper.{k} is x, y, reach x, reach y and fade"));
        }
        let v: Vec<String> = v.iter().map(|x| format!("{:?}", *x as f32)).collect();
        let name = if k == "glow" { "GLOW".to_string() } else { format!("WALL_{}", upper_snake(k)) };
        writeln!(o, "pub const {name}: [f32; 5] = [{}];", v.join(", ")).unwrap();
    }
    writeln!(o, "pub const LINE: f32 = {:?};", t.num("shape.line")? as f32).unwrap();
    writeln!(o, "pub const FOCUS_RING: f32 = {:?};", t.num("shape.focus_ring")? as f32).unwrap();
    writeln!(o, "pub const FOCUS_OFFSET: f32 = {:?};", t.num("shape.focus_offset")? as f32).unwrap();
    writeln!(o, "pub const GUTTER_NARROW: f32 = {:?};", t.num("shape.gutter_narrow")? as f32).unwrap();
    writeln!(o, "pub const GUTTER_WIDE: f32 = {:?};", t.num("shape.gutter_wide")? as f32).unwrap();
    writeln!(o, "pub const COLUMNS: usize = {};", t.num("shape.columns")? as usize).unwrap();
    o.push('\n');
    for (k, v) in t.table("motion")? {
        if let Some(ms) = v.as_float().or_else(|| v.as_integer().map(|i| i as f64)) {
            writeln!(o, "pub const MOTION_{}: f32 = {:?};", upper_snake(&k), (ms / 1000.0) as f32).unwrap();
        }
    }
    for k in ["ease_out", "ease_in"] {
        let arr = t.get(&format!("motion.{k}"))?.as_array().ok_or("tokens: an easing is four numbers")?;
        let v: Vec<String> = arr
            .iter()
            .map(|x| format!("{:?}", x.as_float().or_else(|| x.as_integer().map(|i| i as f64)).unwrap_or(0.0) as f32))
            .collect();
        writeln!(o, "pub const {}: [f32; 4] = [{}];", upper_snake(k), v.join(", ")).unwrap();
    }
    writeln!(o, "\npub const BRAND: &str = {:?};", t.str("meta.name")?).unwrap();
    writeln!(o, "pub const BRAND_URL: &str = {:?};", t.str("meta.url")?).unwrap();
    Ok(o)
}

fn css_name(n: &str) -> String {
    n.replace('_', "-")
}

fn css_colour_name(n: &str) -> String {
    match n {
        "shadow" | "shadow_soft" => format!("{}-color", css_name(n)),
        _ => css_name(n),
    }
}

fn css_colors(t: &Tokens, cast: &str, o: &mut String) -> Result<(), String> {
    for n in COLOR_NAMES {
        writeln!(o, "  --{}: {};", css_colour_name(n), css_color(t.color(cast, n)?)).unwrap();
    }
    for (i, g) in t.groups(cast)?.into_iter().enumerate() {
        writeln!(o, "  --group-{}: {};", i + 1, css_color(g)).unwrap();
    }
    for (list, prefix, first) in [("tag_soft", "tag-soft", 1), ("tag_text", "tag-text", 1), ("avatars", "avatar", 1), ("mesh", "mesh", 0), ("cover_base", "cover-base", 1), ("cover_a", "cover-a", 1), ("cover_b", "cover-b", 1), ("mark", "mark", 0)] {
        for (i, c) in t.list(cast, list)?.into_iter().enumerate() {
            writeln!(o, "  --{prefix}-{}: {};", i + first, css_color(c)).unwrap();
        }
    }
    writeln!(o, "  --edge-shadow: inset 0 1px 0 var(--edge);").unwrap();
    for k in SHADOWS {
        let l: Vec<String> = t
            .shadow(cast, k)?
            .into_iter()
            .map(|l| format!("{}px {}px {}px {}px {}", l.x, l.y, l.blur, l.spread, css_color(l.color)))
            .collect();
        let name = if k == "lift" { "shadow".to_string() } else { format!("shadow-{k}") };
        writeln!(o, "  --{name}: {};", l.join(", ")).unwrap();
    }
    let mut layers = Vec::new();
    for k in WALLS {
        let v = t.numbers(&format!("wallpaper.{k}"))?;
        let name = if k == "glow" { "glow".to_string() } else { format!("wall_{k}") };
        let c = t.color(cast, &name)?;
        let clear = Rgba(c.0, c.1, c.2, 0);
        layers.push(format!(
            "radial-gradient({}% {}% at {}% {}%, {} 0, {} {}%)",
            pct(v[2]),
            pct(v[3]),
            pct(v[0]),
            pct(v[1]),
            css_color(c),
            css_color(clear),
            pct(v[4])
        ));
    }
    layers.reverse();
    layers.push(format!("linear-gradient(135deg, {}, {})", css_color(t.color(cast, "wall_from")?), css_color(t.color(cast, "wall_to")?)));
    writeln!(o, "  --wallpaper: {};", layers.join(", ")).unwrap();
    Ok(())
}

fn pct(x: f64) -> f64 {
    (x * 1000.0).round() / 10.0
}

fn css_light(t: &Tokens, selector: &str, o: &mut String) -> Result<(), String> {
    writeln!(o, "{selector} {{\n  color-scheme: light;").unwrap();
    css_colors(t, "light", o)?;
    o.push_str("}\n");
    Ok(())
}

pub fn css(t: &Tokens) -> Result<String, String> {
    let mut o = String::new();
    o.push_str("/* generated from tokens/ncf.toml by ncf tokens here--- */\n\n");
    o.push_str(":root {\n  color-scheme: dark;\n");
    css_colors(t, "dark", &mut o)?;
    for (name, c) in BRIGHT_NAMES.iter().zip(t.brights("dark")?) {
        writeln!(o, "  --{name}: {};", css_color(c)).unwrap();
    }
    for (i, c) in t.brights("dark")?.into_iter().enumerate() {
        writeln!(o, "  --bright-{}: {};", i + 1, css_color(c)).unwrap();
    }
    for (alias, to) in [
        ("bg", "void"),
        ("surface", "deep"),
        ("surface-2", "panel-2"),
        ("accent", "signal"),
        ("accent-hover", "signal-deep"),
        ("link", "signal-hi"),
        ("on-accent", "ink"),
    ] {
        writeln!(o, "  --{alias}: var(--{to});").unwrap();
    }
    let family = |role: &str| -> Result<String, String> { t.str(&format!("font.{role}.family")) };
    writeln!(o, "  --display: \"{}\", ui-sans-serif, system-ui, sans-serif;", family("display")?).unwrap();
    writeln!(o, "  --font: \"{}\", ui-sans-serif, system-ui, -apple-system, \"Segoe UI\", sans-serif;", family("ui")?).unwrap();
    writeln!(o, "  --mono: \"{}\", ui-monospace, \"SF Mono\", Menlo, monospace;", family("hud")?).unwrap();
    for role in FONT_ROLES {
        writeln!(o, "  --{role}-weight: {};", t.num(&format!("font.{role}.weight"))?).unwrap();
        writeln!(o, "  --{role}-stretch: {}%;", t.num(&format!("font.{role}.stretch"))?).unwrap();
        writeln!(o, "  --{role}-tracking: {}em;", t.num(&format!("font.{role}.tracking"))?).unwrap();
    }
    for name in TYPES {
        let s = t.type_style(name)?;
        let css = name.replace('_', "-");
        writeln!(o, "  --type-{css}-size: {}px;", s.size).unwrap();
        writeln!(o, "  --type-{css}-line: {};", s.line).unwrap();
        writeln!(o, "  --type-{css}-weight: {};", s.weight).unwrap();
        writeln!(o, "  --type-{css}-width: {}%;", s.width).unwrap();
        writeln!(o, "  --type-{css}-tracking: {}em;", s.tracking).unwrap();
    }
    for (k, v) in t.table("size.web")? {
        let name = if k.starts_with('t') && k.len() == 2 { format!("t-{}", &k[1..]) } else { format!("t-{k}") };
        writeln!(o, "  --{name}: {};", v.as_str().ok_or("tokens: size.web is not text")?).unwrap();
    }
    for (k, v) in t.table("space")? {
        writeln!(o, "  --s-{}: {}px;", k.trim_start_matches('s'), v.as_integer().unwrap_or(0)).unwrap();
    }
    for (r, css) in RADII.iter().zip(["r-xs", "r-sm", "r", "r-lg", "r-xl", "r-pill"]) {
        writeln!(o, "  --{css}: {}px;", t.radius(r)?).unwrap();
    }
    writeln!(o, "  --focus-ring: {}px;", t.num("shape.focus_ring")?).unwrap();
    writeln!(o, "  --focus-offset: {}px;", t.num("shape.focus_offset")?).unwrap();
    writeln!(o, "  --gutter: {}px;", t.num("shape.gutter_narrow")?).unwrap();
    writeln!(o, "  --columns: {};", t.num("shape.columns")?).unwrap();
    writeln!(o, "  --vp-wide: 1440px;").unwrap();
    for k in ["fast", "quick", "base", "slow"] {
        let ms = t.num(&format!("motion.{k}"))?;
        writeln!(o, "  --m-{}: {}ms;", ms, ms).unwrap();
    }
    for k in ["press", "toast_in", "toast_out", "spin", "blink"] {
        writeln!(o, "  --m-{}: {}ms;", css_name(k), t.num(&format!("motion.{k}"))?).unwrap();
    }
    for (k, v) in t.table("layout")? {
        writeln!(o, "  --l-{}: {}px;", css_name(&k), v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).unwrap_or(0.0)).unwrap();
    }
    for k in ["ease_out", "ease_in"] {
        let arr = t.get(&format!("motion.{k}"))?.as_array().ok_or("tokens: an easing is four numbers")?;
        let v: Vec<String> = arr
            .iter()
            .map(|x| x.as_float().or_else(|| x.as_integer().map(|i| i as f64)).unwrap_or(0.0).to_string())
            .collect();
        writeln!(o, "  --{}: cubic-bezier({});", css_name(k), v.join(", ")).unwrap();
    }
    o.push_str("}\n\n");
    writeln!(o, "@media (min-width: 768px) {{ :root {{ --gutter: {}px; }} }}\n", t.num("shape.gutter_wide")?).unwrap();
    o.push_str("@media (prefers-color-scheme: light) {\n");
    let mut inner = String::new();
    css_light(t, ":root:not([data-theme])", &mut inner)?;
    for line in inner.lines() {
        writeln!(o, "  {line}").unwrap();
    }
    o.push_str("}\n\n");
    css_light(t, "[data-theme=\"light\"]", &mut o)?;
    o.push_str("\n[data-theme=\"dark\"] {\n  color-scheme: dark;\n");
    css_colors(t, "dark", &mut o)?;
    o.push_str("}\n");
    Ok(o)
}

pub fn luminance(c: Rgba) -> f64 {
    let ch = |v: u8| {
        let s = v as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(c.0) + 0.7152 * ch(c.1) + 0.0722 * ch(c.2)
}

pub fn contrast(a: Rgba, b: Rgba) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

pub const TOKENS_PATH: &str = "tokens/ncf.toml";
pub const RUST_PATH: &str = "crates/ncf/src/tokens.rs";
pub const CSS_PATH: &str = "web/ncf-tokens.css";

pub fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn generate() -> Result<(String, String), String> {
    let text = std::fs::read_to_string(root().join(TOKENS_PATH)).map_err(|e| format!("{TOKENS_PATH}: {e}"))?;
    let t = Tokens::load(&text)?;
    Ok((rust(&t)?, css(&t)?))
}

pub fn write() -> Result<(), String> {
    let (r, c) = generate()?;
    std::fs::write(root().join(RUST_PATH), r).map_err(|e| e.to_string())?;
    std::fs::write(root().join(CSS_PATH), c).map_err(|e| e.to_string())?;
    Ok(())
}
