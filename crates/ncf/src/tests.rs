use eframe::egui::{self, pos2, Key, Modifiers, Pos2};

use crate::icons::Icon;
use crate::keys::{self, Command, Keymap};
use crate::mark::{self, AppMark};
use crate::settings::Look;
use crate::testing::Harness;
use crate::theme::{self, pal};
use crate::{tokens, ui, update};

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(crate) fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn both_casts_come_from_the_tokens() {
    let _g = lock();
    let d = theme::palette(true);
    assert!(d.dark);
    assert_eq!(d.void, egui::Color32::from_rgb(0x09, 0x09, 0x0B));
    assert_eq!(d.signal, egui::Color32::from_rgb(0xFA, 0xFA, 0xFA));
    assert_eq!(d.focus, egui::Color32::from_rgb(0x9D, 0x8C, 0xFF));
    let l = theme::palette(false);
    assert!(!l.dark);
    assert_eq!(l.void, egui::Color32::from_rgb(0xF4, 0xF4, 0xF5));
    assert_eq!(l.signal, l.text, "the accent is ink in the light cast");
    assert_eq!(d.signal, d.text, "and white in the dark cast");
    assert_eq!(l.avatars, d.avatars, "avatars are the same in both casts");
    assert_eq!(l.mesh[1], egui::Color32::from_rgb(0xFF, 0x6A, 0x3D), "coral lives on in the mesh");
    assert_eq!(l.selected(), (l.nav_on, l.nav_on_text), "selection is a soft fill, not an inversion");
    assert_ne!(l.text, d.text);
    assert_eq!(theme::RADIUS, tokens::RADIUS_SM);
    assert_eq!([tokens::RADIUS_XS, tokens::RADIUS_SM, tokens::RADIUS_MD, tokens::RADIUS_LG, tokens::RADIUS_XL], [8.0, 10.0, 12.0, 18.0, 22.0]);
    assert_eq!(tokens::BRAND_URL, "https://nativecompute.net");
}

#[test]
fn every_component_draws_in_both_casts() {
    let _g = lock();
    let mut h = Harness::new(1000.0, 800.0);
    for dark in [true, false] {
        theme::set_palette(dark);
        theme::apply(&h.ctx);
        let mut on = true;
        let mut value = 0.5f32;
        let mut text = String::from("Hello");
        h.frames(3, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui::giant(ui, "Good morning", 34.0);
                ui::eyebrow(ui, "Your library / 4 scripts");
                ui::heading(ui, "Heading");
                ui::body(ui, "Body text");
                ui::caption(ui, "Caption");
                ui.horizontal(|ui| {
                    ui::button(ui, "Primary", Some(Icon::Plus), true);
                    ui::button(ui, "Ghost", None, false);
                    ui::quiet_button(ui, "Quiet", None);
                    ui::icon_button(ui, Icon::Settings, "Settings", 28.0);
                    ui::chip_button(ui, "Tag");
                    ui::link(ui, "nativecompute.net");
                });
                ui::tabs(ui, &["Write", "Cards", "Read"], 1);
                ui::toggle_row(ui, "Animations", "Every transition.", &mut on);
                ui::slider(ui, &mut value, 0.0..=1.0);
                ui::field(ui, &mut text, "Search", 300.0);
                ui::section(ui, "Section");
                ui::separator(ui);
                ui::swatch(ui, pal().group(2), "Colour", true, None);
                let r = ui.available_rect_before_wrap();
                theme::panel(ui.painter(), egui::Rect::from_min_size(r.min, egui::vec2(200.0, 80.0)));
                crate::chrome::column_guides(ui.painter(), r);
                mark::NATIVECOMPUTE.paint(ui.painter(), egui::Rect::from_min_size(r.min, egui::vec2(64.0, 64.0)));
            });
        });
    }
    theme::set_palette(true);
}

#[test]
fn a_button_a_toggle_and_tabs_answer_the_pointer() {
    let _g = lock();
    let mut h = Harness::new(600.0, 400.0);
    let mut rects: Vec<egui::Rect> = Vec::new();
    let mut clicked = false;
    let mut on = false;
    let mut picked = None;
    let draw = |ctx: &egui::Context, rects: &mut Vec<egui::Rect>, clicked: &mut bool, on: &mut bool, picked: &mut Option<usize>| {
        egui::CentralPanel::default().show(ctx, |ui| {
            rects.clear();
            let r = ui::button_response(ui, "Go", None, true, None);
            rects.push(r.rect);
            if r.clicked() {
                *clicked = true;
            }
            let before = ui.cursor().min;
            ui::toggle(ui, on);
            rects.push(egui::Rect::from_min_size(before, egui::vec2(36.0, 20.0)));
            let before = ui.cursor().min;
            if let Some(k) = ui::tabs(ui, &["One", "Two"], 0) {
                *picked = Some(k);
            }
            rects.push(egui::Rect::from_min_size(before, egui::vec2(200.0, 32.0)));
        });
    };
    h.frames(2, |ctx| draw(ctx, &mut rects, &mut clicked, &mut on, &mut picked));
    let (button, toggle, tabs) = (rects[0], rects[1], rects[2]);
    h.click(button.center(), |ctx| draw(ctx, &mut rects, &mut clicked, &mut on, &mut picked));
    assert!(clicked);
    h.click(toggle.center(), |ctx| draw(ctx, &mut rects, &mut clicked, &mut on, &mut picked));
    assert!(on);
    h.click(Pos2::new(tabs.left() + 72.0 * 1.5, tabs.center().y), |ctx| draw(ctx, &mut rects, &mut clicked, &mut on, &mut picked));
    assert_eq!(picked, Some(1));
}

#[test]
fn text_is_cut_to_its_measured_width() {
    let _g = lock();
    let mut h = Harness::new(400.0, 300.0);
    h.run(|ctx| {
        let font = theme::font_display(22.0);
        let long = "A TITLE FAR TOO LONG FOR ANY CARD IT COULD BE PUT ON";
        let cut = ui::elide_to_width(ctx, long, font.clone(), 0.0, 180.0);
        assert!(theme::tracked_width(ctx, &cut, font.clone(), 0.0) <= 180.0);
        assert!(cut.ends_with('\u{2026}'));
        assert_eq!(ui::elide_to_width(ctx, "SHORT", font, 0.0, 400.0), "SHORT");
    });
}

const TEST_MARK: AppMark = AppMark::drawn(
    "Test",
    &[
        mark::Part::Capsule { from: (0.27, 0.83), to: (0.49, 0.17), width: mark::SLAB, ink: mark::Ink::Chrome },
        mark::Part::Capsule { from: (0.585, 0.83), to: (0.805, 0.17), width: mark::LINE, ink: mark::Ink::Signal },
    ],
);

fn px_at(px: &[u8], n: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * n + x) * 4) as usize;
    [px[i], px[i + 1], px[i + 2], px[i + 3]]
}

#[test]
fn an_app_mark_sits_on_the_bento_tile() {
    let svg = TEST_MARK.svg();
    assert!(svg.starts_with("<svg"));
    assert_eq!(svg.matches("<polygon").count(), 2);
    assert!(svg.contains("radialGradient") && svg.contains("#131318"));
    let n = 128u32;
    let px = TEST_MARK.rgba(n);
    assert_eq!(px_at(&px, n, 0, 0)[3], 0, "rounded tile corner");
    let warm = px_at(&px, n, 12, 12);
    assert!(warm[0] > 150 && warm[0] > warm[1] && warm[1] > warm[2], "coral glow in the top-left: {warm:?}");
    let ink = px_at(&px, n, 118, 118);
    assert!(ink.iter().take(3).zip([0x13u8, 0x13, 0x18]).all(|(a, b)| (*a as i32 - b as i32).abs() <= 6), "ink tile: {ink:?}");
    let ico = TEST_MARK.ico();
    assert_eq!(&ico[..4], &[0, 0, 1, 0]);
    assert_eq!(u16::from_le_bytes([ico[4], ico[5]]), 6);
    let icns = TEST_MARK.icns();
    assert_eq!(&icns[..4], b"icns");
    assert_eq!(TEST_MARK.rgba(64), TEST_MARK.rgba(64), "the same pixels every time");
}

#[test]
fn a_raster_mark_is_centred_and_padded_for_the_mac() {
    let mut rgba = Vec::new();
    for _ in 0..(40 * 20) {
        rgba.extend_from_slice(&[255, 255, 255, 255]);
    }
    let png: &'static [u8] = Box::leak(crate::icon::png_bytes(&rgba, 40, 20).into_boxed_slice());
    let m = AppMark::raster("Raster", png);
    let n = 256u32;
    let px = m.rgba(n);
    let (mut lo, mut hi) = (n, 0);
    for x in 0..n {
        let c = px_at(&px, n, x, n / 2);
        if c[0] > 200 && c[1] > 200 && c[2] > 200 {
            lo = lo.min(x);
            hi = hi.max(x);
        }
    }
    let width = (hi - lo + 1) as f32;
    assert!((width - n as f32 * crate::icon::BENTO_TILE.mark).abs() <= 2.0, "mark is {width}px wide");
    assert!((((lo + hi) as f32 * 0.5) - n as f32 * 0.5).abs() <= 1.0, "and centred");
    let padded = crate::icon::decode_png(&m.png_padded(1024)).unwrap();
    assert_eq!((padded.width, padded.height), (1024, 1024));
    assert_eq!(padded.at(50, 50)[3], 0.0, "macOS icons keep a clear margin");
    assert!(padded.at(512, 1024 - 92)[3] > 0.0, "with a soft shadow under the tile");
    assert!(m.svg().contains("data:image/png;base64,"));
    let back = crate::icon::decode_png(&m.png(32)).unwrap();
    assert_eq!((back.width, back.height), (32, 32));
}

#[test]
fn base64_matches_the_standard_alphabet() {
    assert_eq!(crate::icon::base64(b""), "");
    assert_eq!(crate::icon::base64(b"f"), "Zg==");
    assert_eq!(crate::icon::base64(b"fo"), "Zm8=");
    assert_eq!(crate::icon::base64(b"foo"), "Zm9v");
    assert_eq!(crate::icon::base64(&[0xfb, 0xff]), "+/8=");
}

#[test]
fn the_nativecompute_mark_fills_its_slabs() {
    for slab in crate::brand::SLABS {
        let pts: Vec<Pos2> = slab.iter().map(|(x, y)| pos2(*x * 100.0, *y * 100.0)).collect();
        let tris = mark::triangulate(&pts);
        assert_eq!(tris.len(), (pts.len() - 2) * 3, "every vertex is used once per ear");
        let area: f32 = tris
            .chunks(3)
            .map(|t| {
                let (a, b, c) = (pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
                ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs() * 0.5
            })
            .sum();
        let shoelace: f32 = (0..pts.len())
            .map(|i| {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                a.x * b.y - b.x * a.y
            })
            .sum::<f32>()
            .abs()
            * 0.5;
        assert!((area - shoelace).abs() / shoelace < 0.01, "triangles cover the slab: {area} vs {shoelace}");
    }
    assert!(mark::NATIVECOMPUTE.svg().contains("<polygon"));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cmd {
    Save,
    Find,
}

impl Command for Cmd {
    fn all() -> Vec<Self> {
        vec![Cmd::Save, Cmd::Find]
    }
    fn slug(self) -> String {
        match self {
            Cmd::Save => "save".into(),
            Cmd::Find => "find".into(),
        }
    }
    fn label(self) -> String {
        format!("{self:?}")
    }
    fn group(self) -> &'static str {
        "General"
    }
    fn defaults(self, _web: bool) -> Vec<egui::KeyboardShortcut> {
        match self {
            Cmd::Save => vec![keys::shortcut(Modifiers::COMMAND, Key::S)],
            Cmd::Find => vec![keys::shortcut(Modifiers::COMMAND, Key::F)],
        }
    }
}

#[test]
fn a_keymap_works_for_any_apps_commands() {
    let mut k: Keymap<Cmd> = Keymap::default();
    assert!(k.is_default());
    assert_eq!(k.label(Cmd::Save, false), format!("{}+S", crate::OS.command_key()));
    let chord = keys::parse("Ctrl+Shift+S").unwrap();
    k.set(Cmd::Save, chord, false);
    assert!(k.is_custom(Cmd::Save));
    let text = k.serialize();
    assert_eq!(text, "key.save = Ctrl+Shift+S\n");
    let mut back: Keymap<Cmd> = Keymap::default();
    for line in text.lines() {
        let (key, value) = line.split_once('=').unwrap();
        assert!(back.parse_line(key.trim(), value.trim()));
    }
    assert_eq!(back, k);
    assert_eq!(k.taken_by(&keys::parse("Ctrl+F").unwrap(), Cmd::Save, &Cmd::all(), false), Some(Cmd::Find));
}

#[test]
fn look_settings_round_trip_and_unknown_keys_are_left_alone() {
    let mut l = Look::default();
    assert!(l.appearance == crate::settings::Appearance::System && l.animations && l.check_updates);
    l.set_appearance(crate::settings::Appearance::Light);
    l.font_scale = 1.2;
    assert_eq!(Look::parse(&l.write()), l);
    assert!(!Look::default().read("youtrack_url", "x"));
    assert_eq!(Look::parse("font_scale = 9\n").font_scale, 1.4);
}

#[test]
fn the_update_check_compares_versions_and_reads_github() {
    assert!(update::newer("0.1.0", "v0.1.1"));
    assert!(update::newer("0.9.0", "0.10.0"));
    assert!(!update::newer("1.0.0", "1.0.0-rc1"));
    let r = update::parse(r#"{"tag_name":"v2.1.0","html_url":"https://github.com/NativeCompute/x/releases/tag/v2.1.0"}"#, "NativeCompute/x").unwrap();
    assert_eq!(r.version, "2.1.0");
    let r = update::parse(r#"{"tag_name":"v2.1.0"}"#, "NativeCompute/x").unwrap();
    assert_eq!(r.url, "https://github.com/NativeCompute/x/releases");
}

#[test]
fn the_splash_says_how_the_update_check_went() {
    use crate::splash::status_line;
    use update::{Release, Status};
    assert_eq!(status_line(&Status::Off), None);
    assert_eq!(status_line(&Status::Checking), Some(("Checking for updates…".to_string(), false)));
    assert_eq!(status_line(&Status::Latest), Some(("Up to date".to_string(), false)));
    let r = Release { version: "2.2.0".into(), url: String::new(), art: None };
    assert_eq!(status_line(&Status::Newer(r)), Some(("2.2.0 is out".to_string(), true)));
    assert!(status_line(&Status::Failed).is_some());
    assert_eq!(update::releases_latest("NativeCompute/x"), "https://github.com/NativeCompute/x/releases/latest");
}

#[test]
fn shortcut_labels_name_the_keys_each_platform_has() {
    use crate::Os;
    let c = keys::parse("Ctrl+Alt+Shift+F").unwrap();
    assert_eq!(keys::label_for(&c, Os::Linux), "Ctrl+Alt+Shift+F");
    assert_eq!(keys::label_for(&c, Os::Windows), "Ctrl+Alt+Shift+F");
    assert_eq!(keys::label_for(&c, Os::Mac), "Cmd+Option+Shift+F");
    assert_eq!(keys::text(&c), "Ctrl+Alt+Shift+F", "the settings file spells it the same on every platform");
    assert_eq!(keys::parse("Cmd+Option+F"), keys::parse("Ctrl+Alt+F"));
    let label = keys::label_for(&c, Os::Mac);
    assert!(label.is_ascii(), "plain letters only: the bundled fonts have no Mac key symbols");
    let fonts = one_face("NCFSans-Medium", NCF_SANS[1].1);
    assert!(!fonts.has_glyphs(&egui::FontId::proportional(11.0), "\u{2318}"), "if the font gains the Mac symbols, keycaps may use them");
}

#[test]
fn the_mac_keeps_its_own_shortcuts_and_option_types() {
    use crate::Os;
    let p = |s: &str| keys::parse(s).unwrap();
    for taken in ["Cmd+Q", "Cmd+H", "Cmd+Tab", "Cmd+Space", "Cmd+`", "Cmd+Shift+4"] {
        assert_eq!(keys::refused_for(&p(taken), false, Os::Mac), Some("macOS keeps that one for itself."), "{taken}");
        assert_eq!(keys::refused_for(&p(taken), false, Os::Linux).filter(|w| w.contains("macOS")), None, "{taken} is fine elsewhere");
    }
    assert!(keys::refused_for(&p("Option+1"), false, Os::Mac).unwrap().contains("types a character"));
    assert!(keys::refused_for(&p("Option+N"), false, Os::Mac).is_some());
    assert_eq!(keys::refused_for(&p("Alt+1"), false, Os::Linux), None);
    assert_eq!(keys::refused_for(&p("Cmd+Option+F"), false, Os::Mac), None);
    assert_eq!(keys::refused_for(&p("Cmd+Shift+H"), false, Os::Mac), None);
    assert!(keys::refused_for(&p("Option+Up"), false, Os::Mac).unwrap().starts_with("Option+Up"));
    assert!(keys::refused_for(&p("F"), false, Os::Mac).unwrap().contains("Cmd or Option"));
}

#[test]
fn a_mac_draws_with_metal_first_and_opengl_after() {
    let order = crate::app::renderers();
    assert_eq!(order.last(), Some(&eframe::Renderer::Glow), "OpenGL is always there to fall back on");
    if cfg!(target_os = "macos") {
        assert_eq!(order.len(), 2);
        assert_ne!(order[0], eframe::Renderer::Glow, "Metal comes first on a Mac");
    } else {
        assert_eq!(order, vec![eframe::Renderer::Glow]);
    }
}

#[test]
fn a_mac_window_uses_the_native_frame_and_fits_the_screen() {
    use crate::{chrome, splash, Os};
    use eframe::egui::Vec2;
    assert!(chrome::native_frame(Os::Mac));
    assert!(!chrome::native_frame(Os::Linux) && !chrome::native_frame(Os::Windows));
    assert_eq!(chrome::title_inset(Os::Mac, false), chrome::TRAFFIC_LIGHTS);
    assert_eq!(chrome::title_inset(Os::Mac, true), crate::tokens::LAYOUT_TITLEBAR_PAD, "in full screen the traffic lights are hidden");
    assert_eq!(chrome::title_inset(Os::Linux, false), crate::tokens::LAYOUT_TITLEBAR_PAD);
    let want = Vec2::new(1320.0, 900.0);
    let air = chrome::fit(want, Some(Vec2::new(1440.0, 900.0)), Os::Mac);
    assert!(air.y <= 760.0 && air.x == 1320.0, "{air:?}");
    assert_eq!(chrome::fit(want, Some(Vec2::new(2560.0, 1440.0)), Os::Mac), want);
    assert_eq!(chrome::fit(want, None, Os::Mac), want);
    let at = splash::centred(Vec2::new(1440.0, 900.0), air, Os::Mac);
    assert!(at.y >= 38.0, "below the menu bar: {at:?}");
    assert!(!splash::own_window(Os::Mac) && splash::own_window(Os::Linux));
    assert_eq!(crate::app::first_size(true, Os::Mac), (crate::app::SIZE, crate::app::MIN_SIZE));
    assert_eq!(crate::app::first_size(true, Os::Linux), (splash::CARD, splash::CARD));
    assert_eq!(chrome::clear_color(Os::Linux, eframe::egui::Color32::WHITE), [1.0; 4]);
    assert_eq!(chrome::clear_color(Os::Windows, eframe::egui::Color32::WHITE), [1.0; 4]);
    assert_eq!(chrome::clear_color(Os::Mac, eframe::egui::Color32::WHITE)[3], 1.0);
}

#[test]
fn app_folders_follow_each_platforms_custom() {
    use crate::{platform, Os};
    assert_eq!(platform::folder_name("Field Notes", Os::Linux), "field notes");
    assert_eq!(platform::folder_name("Field Notes", Os::Windows), "Field Notes");
    assert_eq!(platform::folder_name("Field Notes", Os::Mac), "Field Notes");
}

#[test]
fn a_mac_alert_is_safe_applescript() {
    use crate::platform::{alert_script, applescript_text};
    assert_eq!(applescript_text("a \"b\"\\c"), "\"a \\\"b\\\"\\\\c\"");
    assert_eq!(applescript_text("one\ntwo"), "\"one\" & return & \"two\"");
    let script = alert_script("App", "Line one\nIt said \"no\"");
    assert!(script.starts_with("display alert \"App\" message \"Line one\" & return & \"It said \\\"no\\\"\""), "{script}");
    assert!(script.ends_with("as critical buttons {\"OK\"} default button \"OK\""));
}

#[test]
fn the_mac_icon_file_holds_every_size_as_png() {
    let icns = crate::mark::NATIVECOMPUTE.icns();
    assert_eq!(&icns[0..4], b"icns");
    assert_eq!(u32::from_be_bytes(icns[4..8].try_into().unwrap()) as usize, icns.len());
    let mut at = 8;
    let mut seen = Vec::new();
    while at < icns.len() {
        let kind = String::from_utf8(icns[at..at + 4].to_vec()).unwrap();
        let len = u32::from_be_bytes(icns[at + 4..at + 8].try_into().unwrap()) as usize;
        let png = &icns[at + 8..at + len];
        assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n", "{kind}");
        let decoder = png::Decoder::new(std::io::Cursor::new(png));
        let reader = decoder.read_info().unwrap();
        let info = reader.info();
        assert_eq!(info.width, info.height);
        seen.push((kind, info.width));
        at += len;
    }
    assert_eq!(at, icns.len());
    let want = [("icp4", 16), ("icp5", 32), ("ic11", 32), ("ic12", 64), ("ic07", 128), ("ic13", 256), ("ic08", 256), ("ic14", 512), ("ic09", 512), ("ic10", 1024)];
    assert_eq!(seen, want.iter().map(|(k, s)| (k.to_string(), *s)).collect::<Vec<_>>());
}

#[test]
fn the_mac_info_plist_has_what_finder_and_retina_need() {
    let info = crate::AppInfo {
        name: "Field & Notes",
        id: "field-notes",
        version: "1.2.3",
        tagline: "",
        repo: "",
        mark: crate::mark::NATIVECOMPUTE,
        formerly: &[],
    };
    let plist = crate::bundle::info_plist(&info, "field-notes", "Field Notes");
    for (k, v) in [
        ("CFBundleExecutable", "<string>field-notes</string>"),
        ("CFBundleIdentifier", "<string>net.nativecompute.field-notes</string>"),
        ("CFBundleShortVersionString", "<string>1.2.3</string>"),
        ("LSMinimumSystemVersion", "<string>11.0</string>"),
        ("CFBundleName", "<string>Field &amp; Notes</string>"),
        ("CFBundlePackageType", "<string>APPL</string>"),
        ("NSHighResolutionCapable", "<true/>"),
    ] {
        let at = plist.find(&format!("<key>{k}</key>")).unwrap_or_else(|| panic!("{k} missing"));
        assert!(plist[at..].lines().nth(1).unwrap().trim() == v, "{k}");
    }
    assert!(plist.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert_eq!(plist.matches("<key>").count(), plist.matches("</key>").count());
    assert!(!plist.contains("CFBundleDocumentTypes"), "no file types claimed until opening from Finder works");
}

#[test]
fn the_updater_window_draws_every_step_in_both_casts() {
    use crate::updater::work::{Event, Step};
    use crate::updater::{Install, Plan};
    let _g = lock();
    let plan = Plan {
        name: "Field Notes".into(),
        slug: "field-notes".into(),
        repo: "NativeCompute/field-notes".into(),
        version: "1.4.0".into(),
        source: "file:///nowhere".into(),
        install: Install::LinuxLocal { bin: std::path::PathBuf::from("/nowhere/field-notes") },
        data: std::env::temp_dir().join(format!("ncf-updater-ui-{}", std::process::id())),
        parent: 0,
        headless: false,
        reopen: false,
    };
    let info = crate::AppInfo { name: "Field Notes", id: "net.nativecompute.fieldnotes", version: "1.3.0", tagline: "", repo: "NativeCompute/field-notes", mark: crate::mark::AppMark::drawn("Field Notes", &[]), formerly: &[] };
    for dark in [true, false] {
        theme::set_palette(dark);
        let mut h = Harness::new(540.0, 340.0);
        theme::apply(&h.ctx);
        let mut window = crate::updater::window::Updater::new(info, plan.clone(), None, std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)));
        for step in crate::updater::work::STEPS {
            window.state.apply(Event::Step(step));
            if step == Step::Download {
                window.state.apply(Event::Progress(0.42));
            }
            window.state.apply(Event::Line(format!("{step:?} detail")));
            h.frames(2, |ctx| window.ui(ctx));
        }
        window.state.apply(Event::Failed("the download is damaged (its checksum does not match). Nothing was changed".into()));
        h.frames(2, |ctx| window.ui(ctx));
        assert!(window.state.finished());
    }
    let _ = std::fs::remove_dir_all(&plan.data);
}

#[test]
fn debug_mode_opens_only_on_five_held_knocks_within_three_seconds() {
    use crate::debug::Debug;
    let mut d = Debug::default();
    for k in 0..4 {
        assert!(!d.count(true, k as f64 * 0.5), "not before the fifth knock");
    }
    assert!(d.count(true, 2.1));
    assert!(d.on && d.open, "on, with its panel open");
    for k in 0..5 {
        d.count(true, 10.0 + k as f64 * 0.2);
    }
    assert!(!d.on && !d.open, "the same knock turns it off");

    let mut slow = Debug::default();
    for k in 0..8 {
        assert!(!slow.count(true, k as f64 * 1.0), "knocks spread over more than three seconds never add up");
    }
    let mut loose = Debug::default();
    for k in 0..10 {
        assert!(!loose.count(k % 2 == 0, k as f64 * 0.1), "letting go of the keys starts the count again");
    }
    assert!(!loose.on);
}

#[test]
fn the_settings_file_only_mentions_debug_mode_while_it_is_on() {
    let off = Look::default();
    assert_eq!(off.write(), "appearance = system\nlight_mode = no\nanimations = yes\nfont_scale = 1.00\nsplash = yes\ncheck_updates = yes\n", "light_mode stays for older builds");
    assert!(!off.write().contains("debug"));
    let on = Look { debug: true, ..Look::default() };
    assert!(on.write().ends_with("debug = yes\n"));
    assert_eq!(Look::parse(&on.write()), on);
    assert_eq!(Look::parse(&off.write()), off);
}

#[test]
fn the_debug_panel_draws_in_both_casts_and_its_display_switches_apply() {
    use crate::debug::{apply, Debug, Request};
    let _g = lock();
    for dark in [true, false] {
        theme::set_palette(dark);
        let mut h = Harness::new(1320.0, 900.0);
        theme::apply(&h.ctx);
        let mut d = Debug::new(true);
        d.open = true;
        let mut got = Vec::new();
        h.frames(3, |ctx| {
            got = d.panel(ctx, egui::vec2(1320.0, 900.0), |ui, out| {
                if ui::quiet_button(ui, "App trigger", None) {
                    out.push(Request::Confirm);
                }
            });
        });
        assert!(got.is_empty(), "nothing is triggered without a click");
        assert!(apply(&h.ctx, &mut d, &Request::Inspector(true)));
        assert_eq!(d.inspector, crate::debug::OUTLINES);
        #[cfg(debug_assertions)]
        assert!(h.ctx.style().debug.show_interactive_widgets);
        assert!(apply(&h.ctx, &mut d, &Request::WindowSize(crate::debug::LAPTOP)));
        assert!(!apply(&h.ctx, &mut d, &Request::Crash), "left to the app");
        assert!(apply(&h.ctx, &mut d, &Request::Off));
        assert!(!d.on && !d.open && !d.inspector);
        #[cfg(debug_assertions)]
        assert!(!h.ctx.style().debug.show_interactive_widgets);
        let mut hidden = Vec::new();
        h.frames(1, |ctx| hidden = d.panel(ctx, egui::vec2(1320.0, 900.0), |_, _| {}));
        assert!(hidden.is_empty());
    }
    assert_eq!(crate::debug::next_version("2.2.0"), "2.2.1");
    assert_eq!(crate::debug::next_version("v3"), "3.0.1");
}


#[test]
fn the_logo_rasterises_to_its_own_area_with_its_counters_open() {
    let area = |poly: &[(f32, f32)]| {
        (0..poly.len())
            .map(|i| {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum::<f32>()
            .abs()
            * 0.5
    };
    let inside = |pt: (f32, f32), poly: &[(f32, f32)]| {
        let mut odd = false;
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a.1 > pt.1) != (b.1 > pt.1) && pt.0 < a.0 + (pt.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                odd = !odd;
            }
        }
        odd
    };
    let logo = crate::brand::LOGO;
    let mut expected = 0.0;
    let mut counters = 0;
    for (i, poly) in logo.iter().enumerate() {
        let depth = logo.iter().enumerate().filter(|(j, other)| *j != i && inside(poly[0], other)).count();
        if depth % 2 == 1 {
            counters += 1;
            expected -= area(poly);
        } else {
            expected += area(poly);
        }
    }
    assert!(counters >= 5, "the a, e, o, p and the mark's cut leave holes: {counters}");
    for height in [12usize, 20, 139] {
        let (w, h, cov) = mark::logo_coverage(height);
        assert_eq!(h, height);
        assert_eq!(w, mark::logo_width(height as f32).ceil() as usize);
        assert!(cov.iter().all(|c| (0.0..=1.001).contains(c)), "coverage stays a fraction");
        let s = height as f32 / crate::brand::LOGO_SIZE.1;
        let filled: f32 = cov.iter().sum::<f32>() / (s * s);
        assert!((filled - expected).abs() / expected < 0.03, "{height}px: {filled} vs {expected}");
    }
}

#[test]
fn the_logo_paints_as_one_tinted_image_and_reuses_its_texture() {
    let ctx = egui::Context::default();
    for _ in 0..2 {
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let r = ui::logo(ui, 20.0, egui::Color32::WHITE);
                assert!((r.rect.width() - mark::logo_width(20.0)).abs() < 0.5);
            });
        });
    }
    let textures = ctx.tex_manager().read().allocated().filter(|(_, m)| m.name.starts_with("ncf-logo")).count();
    assert_eq!(textures, 1, "one texture per pixel height");
}

// launch here---

fn splash_frames(h: &mut Harness, s: &mut crate::splash::Splash, n: usize) -> bool {
    let mut showing = true;
    for _ in 0..n {
        h.run(|ctx| {
            crate::anim::set_enabled(true);
            showing = s.show(ctx);
        });
    }
    showing
}

#[test]
fn the_splash_waits_for_the_update_check() {
    use crate::splash::Splash;
    let _guard = lock();
    let mut h = Harness::new(900.0, 600.0);
    let info = crate::AppInfo { name: "Field Notes", id: "x", version: "1.3.0", tagline: "", repo: "NativeCompute/field-notes", mark: crate::mark::NATIVECOMPUTE, formerly: &[] };
    let mut s = Splash::inline(info);
    s.set_status(update::Status::Checking);
    splash_frames(&mut h, &mut s, 3);
    std::thread::sleep(std::time::Duration::from_millis(1900));
    assert!(splash_frames(&mut h, &mut s, 3), "still checking, so the splash stays");
    s.set_status(update::Status::Latest);
    splash_frames(&mut h, &mut s, 3);
    std::thread::sleep(std::time::Duration::from_millis(900));
    assert!(!splash_frames(&mut h, &mut s, 3), "the check came back, so the splash goes");
    crate::anim::set_enabled(false);
}

#[test]
fn the_splash_turns_into_the_update_prompt_and_waits_for_a_choice() {
    use crate::splash::{Choice, Offer, Splash};
    let _guard = lock();
    let mut h = Harness::new(900.0, 600.0);
    let info = crate::AppInfo { name: "Field Notes", id: "x", version: "1.3.0", tagline: "", repo: "NativeCompute/field-notes", mark: crate::mark::NATIVECOMPUTE, formerly: &[] };
    let mut s = Splash::inline(info);
    s.set_status(update::Status::Newer(update::Release { version: "1.4.0".into(), url: String::new(), art: None }));
    crate::anim::set_enabled(true);
    assert!(s.wants_offer());
    s.set_offer(Offer::new("1.4.0", true));
    splash_frames(&mut h, &mut s, 40);
    std::thread::sleep(std::time::Duration::from_millis(2100));
    assert!(splash_frames(&mut h, &mut s, 3), "it waits for a choice");
    assert_eq!(s.take_choice(), None);
    h.press(Key::Escape, Modifiers::NONE, |ctx| {
        crate::anim::set_enabled(true);
        s.show(ctx);
    });
    assert_eq!(s.take_choice(), Some(Choice::NotNow));
    std::thread::sleep(std::time::Duration::from_millis(500));
    assert!(!splash_frames(&mut h, &mut s, 3), "then it gets out of the way");

    let mut s = Splash::inline(info);
    s.set_offer(Offer::new("1.4.0", true));
    splash_frames(&mut h, &mut s, 40);
    h.press(Key::Enter, Modifiers::NONE, |ctx| {
        crate::anim::set_enabled(true);
        s.show(ctx);
    });
    assert_eq!(s.take_choice(), Some(Choice::UpdateNow("1.4.0".into())));
    crate::anim::set_enabled(false);
}

#[test]
fn the_update_prompt_blocks_until_answered_in_both_casts() {
    use crate::splash::{prompt, Choice, Offer};
    let _guard = lock();
    let info = crate::AppInfo { name: "Field Notes", id: "x", version: "1.3.0", tagline: "", repo: "NativeCompute/field-notes", mark: crate::mark::NATIVECOMPUTE, formerly: &[] };
    for dark in [true, false] {
        let mut h = Harness::new(1000.0, 700.0);
        theme::set_palette(dark);
        let offer = Offer::new("1.4.0", false);
        let mut got = None;
        h.frames(3, |ctx| got = prompt(ctx, &info, &offer));
        assert_eq!(got, None);
        let mut typed = false;
        h.press(Key::Enter, Modifiers::NONE, |ctx| {
            got = got.clone().or_else(|| prompt(ctx, &info, &offer));
            typed |= ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { .. })));
        });
        assert_eq!(got, Some(Choice::Download("1.4.0".into())), "a copy that can't update itself offers the download");
        assert!(!typed, "keys don't reach the app underneath");
    }
    theme::set_palette(true);
}

const _: () = assert!(crate::splash::CARD.y <= 210.0, "the splash stays compact");
const _: () = assert!(crate::splash::CARD.y + crate::splash::PROMPT_H <= 300.0, "and so does the update prompt");
const _: () = assert!(crate::updater::window::SIZE.y <= 310.0, "and the updater window");

#[test]
fn a_skipped_update_is_remembered_and_absent_until_then() {
    let look = Look::default();
    assert!(!look.write().contains("skipped_update"));
    let skipped = Look { skipped_update: "2.3.0".into(), ..Look::default() };
    assert!(skipped.write().contains("skipped_update = 2.3.0\n"));
    assert_eq!(Look::parse(&skipped.write()).skipped_update, "2.3.0");
}

const NCF_SANS: [(&str, &[u8]); 6] = [
    ("NCFSans-Regular", include_bytes!("../fonts/NCFSans-Regular.ttf")),
    ("NCFSans-Medium", include_bytes!("../fonts/NCFSans-Medium.ttf")),
    ("NCFSans-SemiBold", include_bytes!("../fonts/NCFSans-SemiBold.ttf")),
    ("NCFSans-Bold", include_bytes!("../fonts/NCFSans-Bold.ttf")),
    ("NCFSans-Display", include_bytes!("../fonts/NCFSans-Display.ttf")),
    ("NCFSans-Heading", include_bytes!("../fonts/NCFSans-Heading.ttf")),
];

fn one_face(name: &str, bytes: &'static [u8]) -> eframe::epaint::text::Fonts {
    use eframe::egui::{FontData, FontDefinitions, FontFamily};
    let mut defs = FontDefinitions::empty();
    defs.font_data.insert(name.into(), FontData::from_static(bytes));
    defs.families.insert(FontFamily::Proportional, vec![name.into()]);
    eframe::epaint::text::Fonts::new(1.0, 2048, defs)
}

#[test]
fn every_mona_cut_covers_latin_and_kerns() {
    for (name, bytes) in NCF_SANS {
        let fonts = one_face(name, bytes);
        let id = egui::FontId::proportional(40.0);
        assert!(fonts.has_glyphs(&id, "Aa Zz 0123456789 —–…·“”‘’ éñŁčß€→←↑↓✓×−"), "{name} misses a glyph");
        let w = |s: &str| fonts.layout_no_wrap(s.into(), id.clone(), egui::Color32::WHITE).rect.width();
        assert!(w("AV") < w("A") + w("V") - 0.5, "{name} lost its kerning");
        assert!(w("To") < w("T") + w("o") - 0.5, "{name} lost its kerning");
    }
}

#[test]
fn figures_line_up_in_every_cut() {
    for (name, bytes) in NCF_SANS {
        let fonts = one_face(name, bytes);
        let id = egui::FontId::proportional(20.0);
        let w = |s: &str| fonts.layout_no_wrap(s.into(), id.clone(), egui::Color32::WHITE).rect.width();
        let one = w("1");
        for d in "023456789".chars() {
            assert!((w(&d.to_string()) - one).abs() < 0.01, "{name}: {d} is not as wide as 1");
        }
        assert!((w("1,111") - w("8,808")).abs() < 0.01, "{name}: counts wobble as they change");
        assert!(w("il") < w("mw"), "{name}: letters stay proportional");
    }
    let ctx = egui::Context::default();
    crate::theme::install_fonts(&ctx);
    let _ = ctx.run(Default::default(), |_| {});
    let font = crate::theme::font_hud(crate::theme::T_MICRO);
    assert_eq!(crate::theme::tracked_width(&ctx, "Writers room", font.clone(), 0.8), crate::theme::tracked_width(&ctx, "Writers room", font, 0.0), "labels are never letter-spaced");
}

#[test]
fn the_wide_cuts_are_wider_and_the_display_cut_starts_at_24() {
    use crate::theme;
    let ctx = egui::Context::default();
    theme::install_fonts(&ctx);
    let _ = ctx.run(Default::default(), |_| {});
    let w = |f: egui::FontId| ctx.fonts(|x| x.layout_no_wrap("Your scripts 1,240".into(), f, egui::Color32::WHITE).rect.width());
    let (bold, heading, display) = (w(theme::font_bold(60.0)), w(theme::font_heading(60.0)), w(egui::FontId::new(60.0, theme::display())));
    assert!(heading > bold * 1.025, "the heading cut is wide: {heading} against {bold}");
    assert!(display > heading * 1.01, "the display cut is wider still: {display} against {heading}");
    assert_eq!(theme::DISPLAY_FROM, 24.0);
    assert_eq!(theme::font_display(23.5).family, theme::heading());
    assert_eq!(theme::font_display(24.0).family, theme::display());
    for (n, s) in TYPE_ROWS {
        let f = theme::type_family(s);
        if f == theme::display() {
            assert!(s.size >= theme::DISPLAY_FROM, "{n} uses the display cut under 24px");
        }
        if s.width >= 110 {
            assert_eq!(f, theme::display(), "{n} is a display style");
        } else if s.width > 100 {
            assert_eq!(f, theme::heading(), "{n} is a heading style");
        }
    }
}

const TYPE_ROWS: [(&str, crate::tokens::TypeStyle); 20] = {
    use crate::tokens::*;
    [
        ("hero", TYPE_HERO),
        ("title", TYPE_TITLE),
        ("number", TYPE_NUMBER),
        ("tile_title", TYPE_TILE_TITLE),
        ("dialog", TYPE_DIALOG),
        ("section", TYPE_SECTION),
        ("heading", TYPE_HEADING),
        ("lane", TYPE_LANE),
        ("body", TYPE_BODY),
        ("button", TYPE_BUTTON),
        ("button_sm", TYPE_BUTTON_SM),
        ("button_lg", TYPE_BUTTON_LG),
        ("menu", TYPE_MENU),
        ("label", TYPE_LABEL),
        ("chip", TYPE_CHIP),
        ("caption", TYPE_CAPTION),
        ("eyebrow", TYPE_EYEBROW),
        ("group", TYPE_GROUP),
        ("tag", TYPE_TAG),
        ("kbd", TYPE_KBD),
    ]
};

#[test]
fn the_type_scale_is_the_mesh_brief() {
    let brief: [(&str, f32, f32, u16, u16, f32); 20] = [
        ("hero", 46.0, 1.1, 700, 112, -0.035),
        ("title", 34.0, 1.1, 700, 115, -0.02),
        ("number", 40.0, 1.0, 700, 112, -0.04),
        ("tile_title", 24.0, 1.2, 700, 108, 0.0),
        ("dialog", 18.0, 1.2, 700, 108, 0.0),
        ("section", 17.0, 1.2, 700, 108, 0.0),
        ("heading", 16.0, 1.2, 700, 108, 0.0),
        ("lane", 14.0, 1.2, 700, 108, 0.0),
        ("body", 14.0, 1.5, 400, 100, 0.0),
        ("button", 14.0, 1.2, 600, 100, 0.0),
        ("button_sm", 13.0, 1.2, 600, 100, 0.0),
        ("button_lg", 15.0, 1.2, 600, 100, 0.0),
        ("menu", 13.0, 1.4, 500, 100, 0.0),
        ("label", 13.0, 1.3, 600, 100, 0.0),
        ("chip", 12.0, 1.2, 600, 100, 0.0),
        ("caption", 12.0, 1.4, 400, 100, 0.0),
        ("eyebrow", 12.0, 1.2, 600, 100, 0.04),
        ("group", 11.0, 1.2, 600, 100, 0.06),
        ("tag", 11.0, 1.2, 600, 100, 0.0),
        ("kbd", 11.0, 1.0, 500, 100, 0.0),
    ];
    for ((n, s), (bn, size, line, weight, width, tracking)) in TYPE_ROWS.into_iter().zip(brief) {
        assert_eq!(n, bn);
        assert_eq!((s.size, s.line, s.weight, s.width, s.tracking), (size, line, weight, width, tracking), "{n}");
        assert_eq!(s.upper, n == "eyebrow" || n == "group", "{n}: only eyebrows and group labels are upper case");
    }
    use crate::theme::*;
    assert_eq!([T_TITLE, T_H, T_BODY, T_SM, T_LABEL, T_CAP, T_MICRO], [34.0, 16.0, 14.0, 13.0, 12.0, 12.0, 11.0]);
    assert_eq!((EYEBROW_TRACKING, GROUP_TRACKING), (0.04, 0.06));
    assert_eq!(type_text("Cloud", crate::tokens::TYPE_GROUP), "CLOUD");
    assert_eq!(type_text("Your scripts", crate::tokens::TYPE_HEADING), "Your scripts");
}

#[test]
fn appearance_reads_old_and_new_settings_files() {
    use crate::settings::Appearance::{self, *};
    let a = |text: &str| Look::parse(text).appearance;
    assert_eq!(a(""), System, "a fresh install follows the computer");
    assert_eq!(a("light_mode = no\n"), Dark, "someone who kept dark keeps dark");
    assert_eq!(a("light_mode = yes\n"), Light);
    assert_eq!(a("appearance = system\nlight_mode = yes\n"), System);
    assert_eq!(a("light_mode = yes\nappearance = system\n"), System, "the new key wins in either order");
    assert_eq!(a("appearance = dark\nlight_mode = yes\n"), Dark);
    assert_eq!(a("appearance = sepia\nlight_mode = yes\n"), Light, "an unknown value falls back to the old key");
    for x in Appearance::ALL {
        let mut l = Look::default();
        l.set_appearance(x);
        assert_eq!(Look::parse(&l.write()).appearance, x);
        assert_eq!(Appearance::from_slug(x.slug()), Some(x));
    }
    assert!(Look { appearance: Light, ..Look::default() }.write().contains("light_mode = yes"));
    assert!(Look::default().write().contains("light_mode = no"), "older builds open dark when the choice is the computer's");
}

#[test]
fn the_cast_follows_the_choice_then_the_computer_then_dark() {
    use crate::settings::Appearance::*;
    assert!(!theme::dark_for(Light, Some(true), Some(true)));
    assert!(theme::dark_for(Dark, Some(false), Some(false)));
    assert!(!theme::dark_for(System, Some(false), Some(true)), "the computer's own answer comes first");
    assert!(theme::dark_for(System, Some(true), None));
    assert!(!theme::dark_for(System, None, Some(false)), "then the desktop settings");
    assert!(theme::dark_for(System, None, None), "and dark when nothing answers");
}

#[test]
fn a_desktop_scheme_name_says_dark_or_light() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use crate::platform::scheme_says_dark;
        assert_eq!(scheme_says_dark("'Adwaita-dark'"), Some(true));
        assert_eq!(scheme_says_dark("BreezeDark"), Some(true));
        assert_eq!(scheme_says_dark("'Adwaita'"), Some(false));
        assert_eq!(scheme_says_dark("  "), None);
    }
}

#[test]
fn debug_mode_can_pick_each_appearance() {
    use crate::settings::Appearance;
    let _g = lock();
    let info = crate::AppInfo { name: "Field Notes", id: "x", version: "1.3.0", tagline: "", repo: "NativeCompute/field-notes", mark: crate::mark::NATIVECOMPUTE, formerly: &[] };
    let mut shell = crate::app::Shell::new(info);
    let h = Harness::new(400.0, 300.0);
    for a in Appearance::ALL {
        crate::app::apply_debug(&h.ctx, &mut shell, &crate::debug::Request::Appearance(a));
        assert_eq!(shell.look.appearance, a);
    }
}

fn contrast32(a: egui::Color32, b: egui::Color32) -> f32 {
    let l = |c: egui::Color32| {
        let ch = |v: u8| {
            let s = v as f32 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    };
    let (x, y) = (l(a), l(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[test]
fn the_wallpaper_stays_inside_the_window_and_is_flat() {
    let _g = lock();
    for dark in [true, false] {
        theme::set_palette(dark);
        let p = pal();
        let rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1200.0, 800.0));
        let mesh = theme::wallpaper_shape(rect, theme::R_SM);
        assert!(!mesh.vertices.is_empty());
        for v in &mesh.vertices {
            assert!(rect.expand(1.0).contains(v.pos), "a wallpaper vertex escaped the window");
        }
        let near = |q: Pos2| mesh.vertices.iter().min_by(|a, b| a.pos.distance(q).total_cmp(&b.pos.distance(q))).unwrap().color;
        let centre = near(rect.center());
        let diff = |a: egui::Color32, b: egui::Color32| (a.r() as i32 - b.r() as i32).abs().max((a.g() as i32 - b.g() as i32).abs()).max((a.b() as i32 - b.b() as i32).abs());
        assert!(diff(centre, p.void) <= 1, "the middle of the window is the plain ground");
        for q in [pos2(0.0, 0.0), pos2(1200.0, 0.0), pos2(0.0, 800.0), pos2(1200.0, 800.0)] {
            assert!(diff(near(q), p.void) <= 1, "every corner is the plain ground too");
        }
    }
}

#[test]
fn surfaces_cast_soft_shadows_and_selection_reads() {
    let _g = lock();
    let h = Harness::new(400.0, 300.0);
    for dark in [true, false] {
        theme::set_palette(dark);
        theme::apply(&h.ctx);
        let v = h.ctx.style().visuals.clone();
        assert_ne!(v.window_shadow, egui::epaint::Shadow::NONE);
        assert_ne!(v.popup_shadow, egui::epaint::Shadow::NONE);
        assert_eq!(v.window_rounding, egui::Rounding::same(theme::R_XL));
        let p = pal();
        let (fill, ink) = p.selected();
        assert!(contrast32(fill, ink) >= 4.5);
        let (fill, _, ink) = ui::button_colors(ui::Kind::Primary, 0.0);
        assert_eq!(ink, p.ink, "primary buttons carry the on-accent text");
        assert!(contrast32(fill, ink) >= 4.5);
        let (fill, _, ink) = ui::button_colors(ui::Kind::Primary, 1.0);
        assert!(contrast32(fill, ink) >= 4.5, "and keep it on hover");
        for i in 0..6 {
            assert!(contrast32(p.bright(i), p.on_tile) >= 4.5);
        }
    }
    theme::set_palette(true);
}

#[test]
fn segmented_tabs_share_the_width_they_are_given() {
    let _g = lock();
    let mut h = Harness::new(1000.0, 800.0);
    theme::set_palette(true);
    theme::apply(&h.ctx);
    let tabs = [
        ui::SegTab { label: "Scenes", icon: None, count: None },
        ui::SegTab { label: "Notes", icon: None, count: Some(12) },
        ui::SegTab { label: "Changes", icon: None, count: None },
        ui::SegTab { label: "Cast", icon: None, count: None },
    ];
    let mut sizes = Vec::new();
    h.frames(2, |ctx| {
        sizes.clear();
        egui::CentralPanel::default().show(ctx, |ui| {
            for w in [300.0, 520.0] {
                let got = ui.scope(|ui| {
                    ui::seg_tabs(ui, &tabs, 1, Some(w));
                    ui.min_rect().width()
                });
                sizes.push((w, got.inner));
            }
        });
    });
    for (w, got) in sizes {
        assert!(got <= w + 0.5, "{got} spills past {w}");
    }
}

#[test]
fn a_renamed_app_keeps_its_old_folder_until_it_has_a_new_one() {
    let home = std::env::temp_dir().join(format!("ncf-formerly-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    let info = crate::AppInfo { name: "Tally", id: "tally", version: "1.0.0", tagline: "", repo: "", mark: crate::mark::NATIVECOMPUTE, formerly: &["Ledger"] };
    assert_eq!(info.folder_in(&home, crate::Os::Linux), home.join("tally"), "nothing yet: the new name");
    std::fs::create_dir_all(home.join("ledger")).unwrap();
    std::fs::write(home.join("ledger/settings.conf"), "kept").unwrap();
    assert_eq!(info.folder_in(&home, crate::Os::Linux), home.join("ledger"), "the old folder, where it is");
    assert_eq!(std::fs::read_to_string(home.join("ledger/settings.conf")).unwrap(), "kept");
    assert!(!home.join("tally").exists(), "no new folder is made just by looking");
    assert_eq!(info.folder_in(&home, crate::Os::Mac), home.join("Tally"), "on a Mac the folder keeps its capitals");
    std::fs::create_dir_all(home.join("tally")).unwrap();
    assert_eq!(info.folder_in(&home, crate::Os::Linux), home.join("tally"), "once there is a new folder, it wins");
    assert_eq!(info.former_slugs(), vec!["ledger".to_string()]);
    let _ = std::fs::remove_dir_all(&home);
}

// update art here---

fn png_of(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        writer.write_image_data(&vec![200u8; (w * h * 3) as usize]).unwrap();
    }
    out
}

#[test]
fn an_update_manifest_is_read_with_care() {
    use crate::update::{allowed, art_url, parse_manifest, resolve, slug_of, ART_HOSTS};
    assert_eq!(slug_of("NativeCompute/NativeDraft"), "nativedraft");
    let url = art_url("nativedraft", "v3.1.0");
    assert_eq!(url, "https://nativecompute.net/updates/nativedraft/3.1.0.json");
    let m = parse_manifest(r##"{"title":"Timelines","body":"Branch   the story.","image":"3.1.0.png","accent":"#FF6A3D","link":"https://nativecompute.net/nativedraft"}"##, &url).unwrap();
    assert_eq!(m.title, "Timelines");
    assert_eq!(m.body, "Branch the story.");
    assert_eq!(m.image.as_deref(), Some("https://nativecompute.net/updates/nativedraft/3.1.0.png"));
    assert_eq!(m.accent, Some([0xFF, 0x6A, 0x3D]));
    assert!(m.link.is_some());
    let m = parse_manifest(r#"{"title":"x","image":"/assets/a.png","link":"https://evil.example/x"}"#, &url).unwrap();
    assert_eq!(m.image.as_deref(), Some("https://nativecompute.net/assets/a.png"));
    assert_eq!(m.link, None, "a link off the allowed sites is dropped");
    assert!(parse_manifest(r#"{"title":"x","image":"https://evil.example/a.png"}"#, &url).is_err(), "an image from elsewhere is refused");
    assert!(parse_manifest(r#"{"title":"x","image":"../../secret.png"}"#, &url).is_err());
    assert!(parse_manifest(r#"{"body":"no title"}"#, &url).is_err());
    assert!(parse_manifest("not json", &url).is_err());
    assert!(parse_manifest(&format!(r#"{{"title":"{}"}}"#, "x".repeat(40_000)), &url).is_err(), "too large");
    assert_eq!(parse_manifest(&format!(r#"{{"title":"{}"}}"#, "y".repeat(200)), &url).unwrap().title.chars().count(), 80);
    assert!(!allowed("http://nativecompute.net/a", &ART_HOSTS), "https only");
    assert!(!allowed("https://nativecompute.net.evil.example/a", &ART_HOSTS));
    assert!(!allowed("https://user@nativecompute.net/a", &ART_HOSTS));
    assert!(allowed("https://www.nativecompute.net/a", &ART_HOSTS));
    assert_eq!(resolve(&url, "https://github.com/x.png"), None);
}

#[test]
fn update_art_images_are_png_and_kept_small() {
    use crate::update::{art_from, decode_png, Manifest};
    let pic = decode_png(&png_of(64, 32)).unwrap();
    assert_eq!((pic.width, pic.height, pic.rgba.len()), (64, 32, 64 * 32 * 4));
    assert!(decode_png(&png_of(4096, 8)).is_err(), "too wide");
    assert!(decode_png(b"GIF89a....").is_err());
    let m = Manifest { title: "t".into(), body: String::new(), image: None, accent: None, link: None };
    let art = art_from(&m, Some(&png_of(8, 8)));
    assert!(art.image.is_some());
    let broken = art_from(&m, Some(b"nope"));
    assert!(broken.image.is_none(), "a broken image still leaves the words");
    let offer = crate::splash::Offer::new("3.1.0", true).with_art(Some(art.clone()));
    assert!(crate::splash::prompt_height(&offer) > crate::splash::PROMPT_H + 150.0);
    assert_eq!(crate::splash::prompt_height(&crate::splash::Offer::new("3.1.0", true)), crate::splash::PROMPT_H);
    assert!(!crate::splash::Offer::new("3.1.0", true).managed(true).managed, "a copy that updates itself is not managed");
    assert!(crate::splash::Offer::new("3.1.0", false).managed(true).managed);
}

#[test]
fn the_prompt_draws_update_art_and_offers_read_more() {
    use crate::splash::{prompt, Choice, Offer};
    use crate::update::{art_from, Manifest};
    let m = Manifest { title: "Timelines".into(), body: "Branch the story.".into(), image: None, accent: Some([255, 106, 61]), link: Some("https://nativecompute.net/x".into()) };
    let offer = Offer::new("3.1.0", true).with_art(Some(art_from(&m, Some(&png_of(320, 160)))));
    let _g = lock();
    let info = crate::AppInfo { name: "Field Notes", id: "x", version: "1.3.0", tagline: "", repo: "NativeCompute/field-notes", mark: crate::mark::NATIVECOMPUTE, formerly: &[] };
    let mut h = Harness::new(900.0, 900.0);
    let mut got = None;
    h.frames(3, |ctx| got = prompt(ctx, &info, &offer));
    assert_eq!(got, None);
    let ctx = h.ctx.clone();
    assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(egui::Id::new(("ncf-update-art", "3.1.0".to_string(), 320usize, 160usize)))).is_some(), "the banner was uploaded once");
    let _ = Choice::Open(String::new());
}

fn luminance(c: [f32; 3]) -> f32 {
    let l = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * l(c[0]) + 0.7152 * l(c[1]) + 0.0722 * l(c[2])
}

fn worst_contrast(image: &egui::ColorImage, ppp: f32, area: egui::Rect, text_alpha: f32) -> f32 {
    let text = 250.0 / 255.0;
    let mut worst = f32::MAX;
    for y in (area.top() * ppp) as usize..(area.bottom() * ppp) as usize {
        for x in (area.left() * ppp) as usize..(area.right() * ppp) as usize {
            let c = image.pixels[y * image.size[0] + x];
            let bg = [c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0];
            let fg = bg.map(|b| b + (text - b) * text_alpha);
            let (a, b) = (luminance(fg), luminance(bg));
            worst = worst.min((a.max(b) + 0.05) / (a.min(b) + 0.05));
        }
    }
    worst
}

#[test]
fn hero_text_reads_on_the_mesh_in_both_casts() {
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| egui::Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
    for dark in [false, true] {
        let image = theme::mesh_image(theme::MeshKind::Hero, [1118 * 2, 250 * 2], 2.0, &theme::palette(dark));
        let greeting = worst_contrast(&image, 2.0, rect(34.0, 74.0, 466.0, 119.0), 1.0);
        assert!(greeting >= 4.5, "dark {dark}: the greeting is {greeting:.2}:1 on the hero");
        let eyebrow = worst_contrast(&image, 2.0, rect(34.0, 44.0, 185.0, 56.0), 0.75);
        assert!(eyebrow >= 4.5, "dark {dark}: the eyebrow is {eyebrow:.2}:1 on the hero");
        let body = worst_contrast(&image, 2.0, rect(34.0, 133.0, 392.0, 147.0), 0.86);
        assert!(body >= 4.5, "dark {dark}: the body line is {body:.2}:1 on the hero");
    }
}

#[test]
fn moving_the_mouse_never_makes_a_mesh_texture() {
    let _g = lock();
    let mut h = Harness::new(900.0, 600.0);
    let draw = |ctx: &egui::Context| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let painter = ui.painter();
            theme::mesh(painter, egui::Rect::from_min_size(pos2(10.0, 10.0), egui::vec2(700.0, 250.0)), theme::R_LG, theme::MeshKind::Hero);
            for i in 0..5 {
                let at = pos2(10.0 + i as f32 * 50.0, 280.0);
                theme::mesh(painter, egui::Rect::from_min_size(at, egui::vec2(40.0, 52.0)), theme::R_XS, theme::cover_for(&format!("item {i}")));
            }
            theme::mesh(painter, egui::Rect::from_min_size(pos2(10.0, 350.0), egui::vec2(22.0, 22.0)), 7.0, theme::MeshKind::Mark);
            theme::mesh(painter, egui::Rect::from_min_size(pos2(300.0, 350.0), egui::vec2(360.0, 170.0)), theme::R_MD, theme::MeshKind::Empty);
            theme::gradient_bar(painter, egui::Rect::from_min_size(pos2(10.0, 540.0), egui::vec2(240.0, 8.0)), 0.6);
        });
    };
    let count = |h: &Harness| h.ctx.tex_manager().read().num_allocated();
    theme::set_palette(false);
    h.frames(2, draw);
    let settled = count(&h);
    for i in 0..20 {
        h.run_with(vec![egui::Event::PointerMoved(pos2(20.0 + i as f32 * 30.0, 100.0 + i as f32 * 12.0))], draw);
    }
    assert_eq!(count(&h), settled, "moving the mouse made a texture");
    theme::set_palette(true);
    h.frames(2, draw);
    let both = count(&h);
    assert!(both > settled, "the other cast draws its own mesh");
    theme::set_palette(false);
    h.frames(2, draw);
    assert_eq!(count(&h), both, "switching back reuses the first cast's textures");
}

#[test]
fn the_grain_is_fixed_seamless_and_as_strong_as_the_concept() {
    let tile = theme::grain();
    let n = crate::mesh::GRAIN_TILE * crate::mesh::GRAIN_DENSITY;
    assert_eq!(tile.len(), n * n);
    let sum: u64 = tile.iter().map(|&v| v as u64).sum();
    let mixed = tile.iter().enumerate().fold(0u64, |h, (i, &v)| h.wrapping_mul(31).wrapping_add(v as u64 ^ i as u64));
    assert_eq!((sum, mixed), GRAIN_PRINT, "the grain tile changed");
    let mean = sum as f32 / (n * n) as f32 / 255.0;
    assert!((0.25..=0.45).contains(&mean), "mean grain alpha is {mean:.3}");
    let step = |a: usize, b: usize| (0..n).map(|y| (tile[y * n + a] as f32 - tile[y * n + b] as f32).abs()).sum::<f32>() / n as f32;
    let seam = step(n - 1, 0);
    let inside = step(n / 2, n / 2 + 1);
    assert!(seam < inside * 1.5 && seam > inside * 0.5, "the wrap is a seam: {seam:.1} against {inside:.1}");
}

const GRAIN_PRINT: (u64, u64) = (23460721, 1130381366697798187);

#[test]
fn mesh_corners_are_rounded_and_covers_are_stable() {
    use eframe::epaint::{tessellator::Tessellator, Mesh, TessellationOptions};
    let rect = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(200.0, 100.0));
    let shape = crate::mesh::textured_shape(rect, 18.0, egui::TextureId::Managed(7));
    let mut t = Tessellator::new(1.0, TessellationOptions::default(), [1, 1], Vec::new());
    let mut mesh = Mesh::default();
    t.tessellate_rect(&shape, &mut mesh);
    assert_eq!(mesh.texture_id, egui::TextureId::Managed(7));
    for v in &mesh.vertices {
        let corner = [rect.left_top(), rect.right_top(), rect.left_bottom(), rect.right_bottom()].iter().map(|c| c.distance(v.pos)).fold(f32::MAX, f32::min);
        assert!(corner > 4.0, "a vertex sits in a square corner at {:?}", v.pos);
        assert!((-0.01..=1.01).contains(&v.uv.x) && (-0.01..=1.01).contains(&v.uv.y), "the texture reaches past the shape: {:?}", v.uv);
    }
    assert_eq!(theme::cover_for("crossfire"), theme::cover_for("crossfire"));
    assert_eq!([theme::cover_for(""), theme::cover_for("a"), theme::cover_for("The Long Night")], COVER_PRINT);
    let mut seen = [0; crate::mesh::COVERS];
    for i in 0..60 {
        if let theme::MeshKind::Cover(k) = theme::cover_for(&format!("script {i}")) {
            seen[k] += 1;
        }
    }
    assert!(seen.iter().all(|&n| n >= 10), "covers spread: {seen:?}");
}

const COVER_PRINT: [theme::MeshKind; 3] = [theme::MeshKind::Cover(1), theme::MeshKind::Cover(1), theme::MeshKind::Cover(2)];

fn flat(shapes: &[egui::epaint::ClippedShape]) -> Vec<egui::epaint::Shape> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<egui::epaint::Shape>) {
        match s {
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            other => out.push(other.clone()),
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|c| walk(&c.shape, &mut out));
    out
}

fn shapes_of(h: &mut Harness, events: Vec<egui::Event>, mut ui: impl FnMut(&egui::Context)) -> Vec<egui::epaint::Shape> {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(pos2(0.0, 0.0), h.size)), events, ..Default::default() };
    let ctx = h.ctx.clone();
    flat(&ctx.run(input, |c| ui(c)).shapes)
}

fn key(k: Key) -> egui::Event {
    egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

#[test]
fn every_control_is_the_size_the_brief_gives_it() {
    let _g = lock();
    let mut h = Harness::new(1000.0, 900.0);
    let mut got: Vec<(&str, egui::Vec2)> = Vec::new();
    h.frames(2, |ctx| {
        got.clear();
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut measure = |name: &'static str, ui: &mut egui::Ui, f: &mut dyn FnMut(&mut egui::Ui)| {
                let r = ui.scope(|ui| f(ui)).response.rect;
                got.push((name, r.size()));
            };
            for (name, size) in [("btn sm", ui::Size::Sm), ("btn md", ui::Size::Md), ("btn lg", ui::Size::Lg)] {
                measure(name, ui, &mut |ui| {
                    ui::Btn::new("Export").size(size).show(ui);
                });
            }
            measure("icon", ui, &mut |ui| {
                ui::icon_button(ui, Icon::Settings, "Settings", ui::ICON_BUTTON);
            });
            measure("icon sm", ui, &mut |ui| {
                ui::icon_button(ui, Icon::Settings, "Settings", ui::ICON_BUTTON_SM);
            });
            let tabs = [ui::SegTab::new("Write"), ui::SegTab::new("Read")];
            measure("seg", ui, &mut |ui| {
                ui::seg_tabs(ui, &tabs, 0, None);
            });
            measure("seg sm", ui, &mut |ui| {
                ui::seg_tabs_sized(ui, &tabs, 0, None, ui::Size::Sm);
            });
            measure("menu item", ui, &mut |ui| {
                ui.set_width(240.0);
                ui::MenuItem::new("Copy link").show(ui, &mut Vec::new());
            });
            let mut text = String::new();
            measure("field", ui, &mut |ui| {
                ui::Field::new(&mut text).width(240.0).show(ui);
            });
            let mut on = true;
            measure("switch", ui, &mut |ui| {
                ui::toggle(ui, &mut on);
            });
            measure("chip", ui, &mut |ui| {
                ui::chip(ui, "Draft 3", ui::Chip::Neutral);
            });
            measure("tag", ui, &mut |ui| {
                ui::tag(ui, "Night", Some(0));
            });
        });
    });
    let height = |name: &str| got.iter().find(|(n, _)| *n == name).map(|(_, s)| s.y).unwrap();
    for (name, want) in [
        ("btn sm", 32.0),
        ("btn md", 38.0),
        ("btn lg", 46.0),
        ("icon", 38.0),
        ("icon sm", 32.0),
        ("seg", 32.0 + ui::SEG_PAD * 2.0),
        ("seg sm", 28.0 + ui::SEG_PAD * 2.0),
        ("menu item", 34.0),
        ("field", 38.0),
        ("switch", 26.0),
        ("chip", 24.0),
        ("tag", 20.0),
    ] {
        assert_eq!(height(name), want, "{name} is {} tall, the brief says {want}", height(name));
    }
    assert_eq!(got.iter().find(|(n, _)| *n == "switch").unwrap().1, egui::vec2(44.0, 26.0));
    assert_eq!(ui::seg_height(ui::Size::Md), 32.0);
    assert_eq!(ui::seg_height(ui::Size::Sm), 28.0);
    let reach = h.ctx.style().interaction.interact_radius;
    for name in ["btn sm", "btn md", "btn lg", "icon", "icon sm", "menu item", "field"] {
        assert!(height(name) >= 28.0, "{name} is a hit target under 28");
    }
    assert!(height("seg sm") - ui::SEG_PAD * 2.0 >= 28.0, "a small segment is still 28");
    assert!(height("switch") + reach * 2.0 >= 28.0, "the switch reaches 28 with egui's pointer reach");
}

#[test]
fn keyboard_focus_draws_a_ring_that_follows_the_corners() {
    let _g = lock();
    let mut h = Harness::new(600.0, 400.0);
    let mut rect = egui::Rect::NOTHING;
    let draw = |ctx: &egui::Context, rect: &mut egui::Rect| {
        egui::CentralPanel::default().show(ctx, |ui| {
            *rect = ui::Btn::new("Export").id(egui::Id::new("ring-btn")).show(ui).rect;
        });
    };
    h.frames(2, |ctx| draw(ctx, &mut rect));
    let mut ring = None;
    for events in [vec![key(Key::Tab)], vec![], vec![]] {
        let shapes = shapes_of(&mut h, events, |ctx| draw(ctx, &mut rect));
        ring = shapes.into_iter().find_map(|s| match s {
            egui::epaint::Shape::Rect(r) if r.stroke.color == pal().focus && r.stroke.width == tokens::FOCUS_RING => Some(r),
            _ => None,
        });
    }
    let ring = ring.expect("a keyboard-focused button paints the focus ring");
    let grow = tokens::FOCUS_OFFSET + tokens::FOCUS_RING * 0.5;
    assert_eq!(grow, 3.0);
    assert_eq!(ring.rect, rect.expand(grow));
    assert_eq!(ring.rounding, egui::Rounding::same(theme::R_SM + grow));
    h.click(rect.center(), |ctx| draw(ctx, &mut rect));
    let shapes = shapes_of(&mut h, vec![], |ctx| draw(ctx, &mut rect));
    assert!(
        !shapes.iter().any(|s| matches!(s, egui::epaint::Shape::Rect(r) if r.stroke.color == pal().focus && r.stroke.width == tokens::FOCUS_RING)),
        "a pointer press hides the ring"
    );
}

#[test]
fn the_colour_pairs_components_draw_read_in_both_casts() {
    let _g = lock();
    for dark in [true, false] {
        theme::set_palette(dark);
        let p = pal();
        let on = |top: egui::Color32, ground: egui::Color32| theme::over_ground(top, ground);
        let cast = if dark { "dark" } else { "light" };
        let mut text: Vec<(&str, egui::Color32, egui::Color32)> = Vec::new();
        for (name, kind) in [("primary", ui::Kind::Primary), ("danger", ui::Kind::Danger)] {
            for hot in [0.0, 1.0] {
                let (fill, _, ink) = ui::button_colors(kind, hot);
                text.push((name, ink, on(fill, p.void)));
            }
        }
        let (fill, _, ink) = ui::button_colors(ui::Kind::Secondary, 0.0);
        text.push(("secondary", ink, on(fill, p.void)));
        let (_, _, ink) = ui::button_colors(ui::Kind::Ghost, 0.0);
        text.push(("ghost", ink, p.void));
        text.push(("chip info", p.info_text, on(p.info_soft, p.deep)));
        for i in 0..p.colors.tag_text.len() {
            let (ink, fill) = p.tag(Some(i));
            text.push(("tag", ink, on(fill, p.deep)));
        }
        let (ink, fill) = p.tag(None);
        text.push(("plain tag", ink, on(fill, p.deep)));
        text.push(("toast", p.toast_text, p.toast_bg));
        text.push(("tooltip", p.tooltip_text, p.tooltip));
        text.push(("menu selected", p.signal_hi, on(p.signal_soft, p.menu_bg)));
        text.push(("menu danger", p.danger_hi, p.menu_bg));
        text.push(("segment on", p.text, on(p.seg_on, on(p.sunken, p.void))));
        text.push(("keycap", p.text_2, on(p.sunken, p.deep)));
        text.push(("count badge", p.ink, p.signal));
        text.push(("field error", p.danger_hi, p.void));
        text.push(("link", p.signal_hi, p.void));
        for (name, a, b) in text {
            let c = theme::contrast(a, b);
            assert!(c >= 4.5, "{name} text reads at {c:.2} in the {cast} cast");
        }
        let mut marks: Vec<(&str, egui::Color32, egui::Color32)> = Vec::new();
        for tone in [crate::alerts::Tone::Ok, crate::alerts::Tone::Info, crate::alerts::Tone::Warn, crate::alerts::Tone::Danger] {
            let (_, ink) = tone.toast_icon();
            marks.push(("toast icon", ink, p.toast_bg));
            let (_, fill, ink) = tone.ask_chip();
            marks.push(("ask chip", ink, on(fill, p.menu_bg)));
        }
        marks.push(("focus ring", p.focus, p.void));
        marks.push(("switch on", p.signal, p.deep));
        marks.push(("field focus", p.signal, p.field));
        marks.push(("icon", p.text_2, p.void));
        for (name, a, b) in marks {
            let c = theme::contrast(a, b);
            assert!(c >= 3.0, "{name} reads at {c:.2} in the {cast} cast");
        }
    }
    theme::set_palette(true);
}

#[test]
fn icons_stroke_at_a_tenth_and_only_the_full_star_is_filled() {
    let _g = lock();
    assert!((crate::icons::stroke_width(18.0) - 1.8).abs() < 1e-4);
    assert_eq!(crate::icons::FILLED, [Icon::StarFilled]);
    let mut h = Harness::new(200.0, 200.0);
    let at = egui::Rect::from_min_size(pos2(20.0, 20.0), egui::vec2(18.0, 18.0));
    for icon in &Icon::ALL {
        let shapes = shapes_of(&mut h, vec![], |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                crate::icons::draw(ui.painter(), at, *icon, egui::Color32::WHITE);
            });
        });
        let mut big_fill = false;
        for s in &shapes {
            match s {
                egui::epaint::Shape::LineSegment { stroke, .. } => assert!((stroke.width - 1.8).abs() < 1e-4, "{icon:?} strokes at {}", stroke.width),
                egui::epaint::Shape::Path(path) => {
                    if path.stroke.width > 0.0 {
                        assert!((path.stroke.width - 1.8).abs() < 1e-4, "{icon:?} strokes at {}", path.stroke.width);
                    }
                    if path.fill.a() > 0 && path.points.len() > 2 {
                        let r = egui::Rect::from_points(&path.points);
                        big_fill |= r.width() * r.height() > 9.0;
                    }
                }
                egui::epaint::Shape::Circle(c) => {
                    if c.fill.a() > 0 {
                        big_fill |= c.radius > 2.0;
                    }
                    if c.stroke.width > 0.0 {
                        assert!((c.stroke.width - 1.8).abs() < 1e-4, "{icon:?} rings at {}", c.stroke.width);
                    }
                }
                egui::epaint::Shape::Rect(r) => {
                    if r.fill.a() > 0 {
                        big_fill |= r.rect.area() > 9.0;
                    }
                }
                egui::epaint::Shape::Mesh(m) => {
                    let r = egui::Rect::from_points(&m.vertices.iter().map(|v| v.pos).collect::<Vec<_>>());
                    big_fill |= r.area() > 9.0;
                }
                _ => {}
            }
        }
        assert_eq!(big_fill, crate::icons::FILLED.contains(icon), "{icon:?} {} a filled shape", if big_fill { "paints" } else { "lacks" });
    }
}

#[test]
fn a_toast_rises_in_and_drops_out() {
    let _g = lock();
    crate::anim::set_enabled(true);
    let (y, a) = crate::alerts::toast_motion(0.0, false);
    assert_eq!((y, a), (8.0, 0.0));
    let (y, a) = crate::alerts::toast_motion(tokens::MOTION_TOAST_IN, false);
    assert_eq!((y, a), (0.0, 1.0));
    assert_eq!(tokens::MOTION_TOAST_IN, 0.2);
    let (y, a) = crate::alerts::toast_motion(0.1, false);
    assert!(y < 4.0 && a > 0.5, "the rise eases out");
    let (y, a) = crate::alerts::toast_motion(0.0, true);
    assert_eq!((y, a), (0.0, 1.0));
    let (y, a) = crate::alerts::toast_motion(tokens::MOTION_TOAST_OUT, true);
    assert_eq!((y, a), (6.0, 0.0));
    assert_eq!(tokens::MOTION_TOAST_OUT, 0.3);
    crate::anim::set_enabled(false);
    assert_eq!(crate::alerts::toast_motion(0.0, false), (0.0, 1.0), "with motion off a toast just appears");
}

#[test]
fn enter_never_confirms_a_danger_ask_and_esc_always_cancels() {
    use crate::alerts::{Deck, Tone};
    let _g = lock();
    assert!(!crate::alerts::enter_confirms(Tone::Danger, false));
    assert!(crate::alerts::enter_confirms(Tone::Info, false));
    assert!(!crate::alerts::enter_confirms(Tone::Info, true), "a prompt's field takes its own Enter");
    let mut h = Harness::new(900.0, 700.0);
    let mut deck: Deck<&'static str> = Deck::default();
    deck.ask("Delete Launch notes?", "It goes to the bin.", "Delete", Tone::Danger, "delete");
    let mut got = None;
    for _ in 0..3 {
        h.run(|ctx| got = got.take().or(deck.show(ctx)));
    }
    let shapes = shapes_of(&mut h, vec![], |ctx| got = got.take().or(deck.show(ctx)));
    let words: Vec<String> = shapes
        .iter()
        .filter_map(|s| match s {
            egui::epaint::Shape::Text(t) => Some(t.galley.job.text.clone()),
            _ => None,
        })
        .collect();
    assert!(words.iter().any(|w| w == "Delete"), "the danger button names the action");
    assert!(!words.iter().any(|w| w == "OK" || w == "Yes"));
    for _ in 0..3 {
        h.run_with(vec![key(Key::Enter)], |ctx| got = got.take().or(deck.show(ctx)));
    }
    assert!(got.is_none(), "Enter gives no answer on a danger ask");
    assert!(deck.asking());
    h.run_with(vec![key(Key::Escape)], |ctx| got = got.take().or(deck.show(ctx)));
    assert!(got.is_none(), "Esc is a cancel, not a yes");
    assert!(!deck.asking(), "Esc closes the danger ask");

    deck.ask("Update now?", "", "Update", Tone::Info, "update");
    let mut got = None;
    h.frames(2, |ctx| got = got.take().or(deck.show(ctx)));
    h.run_with(vec![key(Key::Enter)], |ctx| got = got.take().or(deck.show(ctx)));
    assert_eq!(got.map(|a| a.action), Some("update"), "Enter confirms a plain ask");
}

#[test]
fn tags_segments_and_toasts_paint_no_status_dots() {
    use crate::alerts::{Deck, Tone};
    let _g = lock();
    let mut h = Harness::new(1000.0, 800.0);
    for dark in [true, false] {
        theme::set_palette(dark);
        theme::apply(&h.ctx);
        let mut deck: Deck<&'static str> = Deck::default();
        deck.say("Saved", "To Documents.", Tone::Info);
        deck.ok("Exported", "Ledger.pdf");
        deck.warn("Could not save", "The folder is read-only.");
        deck.offer("Moved to the bin", "", Tone::Info, "Undo", "undo");
        let tabs = [ui::SegTab::new("Write"), ui::SegTab { label: "Notes", icon: None, count: Some(3) }, ui::SegTab::new("Read")];
        let mut draw = |ctx: &egui::Context| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for i in 0..6 {
                    ui::tag(ui, "Night", Some(i));
                }
                ui::tag(ui, "Unsorted", None);
                ui::chip(ui, "Blue revision", ui::Chip::Info);
                ui::seg_tabs(ui, &tabs, 1, None);
                ui::seg_tabs_sized(ui, &tabs, 0, Some(400.0), ui::Size::Sm);
            });
            deck.show(ctx);
        };
        h.frames(3, &mut draw);
        let shapes = shapes_of(&mut h, vec![], &mut draw);
        for s in shapes {
            if let egui::epaint::Shape::Circle(c) = s {
                assert!(c.radius <= 2.0 || c.radius >= 4.0, "a {}px dot was painted", c.radius * 2.0);
            }
        }
    }
    theme::set_palette(true);
}

// shell here---

struct ShellProbe {
    parts: crate::app::Parts,
    ran: Vec<String>,
}

impl crate::app::NcfApp for ShellProbe {
    fn ui(&mut self, _ui: &mut egui::Ui, _shell: &mut crate::app::Shell) {}
    fn parts(&self, _shell: &crate::app::Shell) -> crate::app::Parts {
        self.parts
    }
    fn sidebar(&mut self, ui: &mut egui::Ui, _shell: &mut crate::app::Shell) {
        ui::side_primary(ui, "New script", Icon::Plus);
        ui::side_section(ui, "Library");
        for (k, name) in ["Home", "Scripts", "Starred"].iter().enumerate() {
            ui::side_link(ui, Icon::File, name, None, k == 0);
        }
    }
    fn palette_items(&mut self, _shell: &crate::app::Shell) -> Vec<ui::PaletteItem> {
        ["Scenes", "Search the script", "Settle notes", "Cast"].iter().map(|l| ui::PaletteItem::new("Go", l, &format!("go:{l}"))).collect()
    }
    fn run(&mut self, action: &str, _shell: &mut crate::app::Shell) {
        self.ran.push(action.to_string());
    }
}

fn shell_probe(parts: crate::app::Parts) -> (crate::app::Shell, ShellProbe) {
    let info = crate::AppInfo { name: "Field Notes", id: "net.nativecompute.ncf-shell-test", version: "1.3.0", tagline: "", repo: "", mark: crate::mark::NATIVECOMPUTE, formerly: &[] };
    let mut shell = crate::app::Shell::new(info);
    shell.look.check_updates = false;
    (shell, ShellProbe { parts, ran: Vec::new() })
}

fn chord(k: Key) -> egui::Event {
    egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }
}

#[test]
fn the_shell_regions_are_the_brief_sizes_and_fill_the_window() {
    use crate::app::{regions, Parts};
    let screen = |w: f32, h: f32| egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(w, h));
    let r = regions(screen(1320.0, 900.0), Parts::ALL);
    assert_eq!(r.title.height(), 52.0);
    assert_eq!(r.sidebar.unwrap().width(), 232.0);
    assert_eq!(r.inspector.unwrap().width(), 300.0);
    assert_eq!(r.status.unwrap().height(), 38.0);
    assert_eq!(r.toolbar.unwrap().height(), crate::app::TOOLBAR_H);
    assert_eq!(r.stage.width(), 1320.0 - 232.0 - 300.0);
    let narrow = regions(screen(1000.0, 700.0), Parts::ALL);
    assert!(narrow.inspector.is_none());
    assert_eq!(narrow.stage.width(), 1000.0 - 232.0);
    assert!(regions(screen(1080.0, 700.0), Parts::ALL).inspector.is_some());
    let bare = regions(screen(1320.0, 900.0), Parts::default());
    assert!(bare.sidebar.is_none() && bare.toolbar.is_none() && bare.inspector.is_none() && bare.status.is_none());
    assert_eq!(bare.stage, egui::Rect::from_min_max(pos2(0.0, 52.0), pos2(1320.0, 900.0)));
    for (w, h) in [(880.0, 580.0), (1000.0, 700.0), (1320.0, 900.0)] {
        let r = regions(screen(w, h), Parts::ALL);
        let all: Vec<egui::Rect> = [Some(r.title), r.sidebar, r.toolbar, Some(r.stage), r.inspector, r.status].into_iter().flatten().collect();
        let mut area = 0.0;
        for (i, a) in all.iter().enumerate() {
            assert!(a.width() > 0.0 && a.height() > 0.0, "{w}x{h}: an empty region");
            assert!(screen(w, h).contains_rect(*a));
            area += a.area();
            for b in &all[i + 1..] {
                assert!(a.intersect(*b).area() <= 0.0, "{w}x{h}: {a:?} overlaps {b:?}");
            }
        }
        assert_eq!(area, w * h, "{w}x{h}: the regions leave a gap");
    }
}

#[test]
fn the_palette_ranks_prefixes_first_and_needs_every_word() {
    let items: Vec<ui::PaletteItem> = [("Go", "Open the cast list"), ("Go", "Cast"), ("Edit", "Recast scene"), ("Go", "Scene cards"), ("App", "Open settings")].iter().map(|(g, l)| ui::PaletteItem::new(g, l, l)).collect();
    assert_eq!(ui::palette_filter(&items, ""), vec![0, 1, 2, 3, 4]);
    assert_eq!(ui::palette_filter(&items, "cast"), vec![1, 0, 2]);
    assert_eq!(ui::palette_filter(&items, "CAST"), vec![1, 0, 2]);
    assert_eq!(ui::palette_filter(&items, "scene cast"), vec![2]);
    assert_eq!(ui::palette_filter(&items, "open"), vec![0, 4]);
    assert_eq!(ui::palette_filter(&items, "go scene"), vec![3]);
    assert!(ui::palette_filter(&items, "zebra").is_empty());
}

#[test]
fn the_palette_opens_on_the_chord_filters_and_runs_through_run() {
    let _g = lock();
    let (mut shell, mut app) = shell_probe(crate::app::Parts::ALL);
    let mut h = Harness::new(1320.0, 900.0);
    h.frames(2, |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    h.run_with(vec![chord(Key::K)], |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    h.frames(2, |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    assert!(shell.palette_open());
    h.run_with(vec![chord(Key::K)], |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    assert!(!shell.palette_open());
    h.run_with(vec![chord(Key::K)], |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    h.frames(2, |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    h.type_text("s", |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    h.frames(2, |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    for k in [Key::ArrowDown, Key::ArrowDown, Key::Enter] {
        h.run_with(vec![key(k)], |ctx| crate::app::frame(ctx, &mut app, &mut shell));
        h.run(|ctx| crate::app::frame(ctx, &mut app, &mut shell));
    }
    assert_eq!(app.ran, vec!["go:Settle notes".to_string()]);
    assert!(!shell.palette_open());
    h.run_with(vec![chord(Key::K)], |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    h.frames(2, |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    h.run_with(vec![key(Key::Escape)], |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    h.run(|ctx| crate::app::frame(ctx, &mut app, &mut shell));
    assert!(!shell.palette_open());
    assert_eq!(app.ran.len(), 1);
    shell.ask("Delete Crossfire?", "It goes to the bin.", "Delete", true, "delete");
    h.run(|ctx| crate::app::frame(ctx, &mut app, &mut shell));
    h.run_with(vec![chord(Key::K)], |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    h.run(|ctx| crate::app::frame(ctx, &mut app, &mut shell));
    assert!(!shell.palette_open());
}

#[test]
fn ncf_palette_items_run_settings_and_the_cast() {
    let _g = lock();
    let (mut shell, _app) = shell_probe(crate::app::Parts::default());
    let h = Harness::new(1320.0, 900.0);
    let items = crate::app::ncf_items(&shell);
    assert!(items.iter().all(|i| i.group == "App" && i.action.starts_with("ncf-")));
    assert!(!items.iter().any(|i| i.action == "ncf-check-updates"), "no repo, so no update check");
    assert!(crate::app::run_ncf(&h.ctx, &mut shell, "ncf-settings"));
    assert!(shell.settings_open());
    theme::set_palette(true);
    assert!(crate::app::run_ncf(&h.ctx, &mut shell, "ncf-cast"));
    assert_eq!(shell.look.appearance, crate::settings::Appearance::Light);
    assert!(!crate::app::run_ncf(&h.ctx, &mut shell, "go:Cast"));
    theme::set_palette(true);
}

#[test]
fn the_sidebar_footer_holds_settings_and_no_account_row_when_signed_out() {
    let _g = lock();
    let (mut shell, mut app) = shell_probe(crate::app::Parts::ALL);
    let mut h = Harness::new(1320.0, 900.0);
    h.frames(2, |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    let shapes = shapes_of(&mut h, Vec::new(), |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    let foot_top = 900.0 - tokens::LAYOUT_SIDE_PAD_Y - crate::app::sidebar_foot_h(false);
    let foot: Vec<String> = shapes
        .iter()
        .filter_map(|s| match s {
            egui::epaint::Shape::Text(t) if t.pos.y > foot_top && t.pos.x < tokens::LAYOUT_SIDE_W => Some(t.galley.text().to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(foot, vec!["Settings".to_string()]);
    let at = pos2(tokens::LAYOUT_SIDE_W * 0.5, 900.0 - tokens::LAYOUT_SIDE_PAD_Y - ui::SIDE_ROW_H * 0.5);
    h.click(at, |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    assert!(shell.settings_open());
}

#[test]
fn tab_reaches_the_search_trigger_and_every_sidebar_link_with_a_ring() {
    let _g = lock();
    let (mut shell, mut app) = shell_probe(crate::app::Parts::ALL);
    let mut h = Harness::new(1320.0, 900.0);
    h.frames(2, |ctx| crate::app::frame(ctx, &mut app, &mut shell));
    let mut seen: Vec<egui::Rect> = Vec::new();
    for _ in 0..16 {
        h.run_with(vec![key(Key::Tab)], |ctx| crate::app::frame(ctx, &mut app, &mut shell));
        let shapes = shapes_of(&mut h, Vec::new(), |ctx| crate::app::frame(ctx, &mut app, &mut shell));
        let Some(rect) = h.ctx.memory(|m| m.focused()).and_then(|id| h.ctx.read_response(id)).map(|r| r.rect) else {
            continue;
        };
        let ring = shapes.iter().any(|s| matches!(s, egui::epaint::Shape::Rect(r) if r.stroke.color == pal().focus && r.rect.contains_rect(rect)));
        assert!(ring, "no ring around {rect:?}");
        seen.push(rect);
    }
    let in_title = seen.iter().filter(|r| r.bottom() <= 52.0 && r.center().x > 500.0 && r.center().x < 820.0).count();
    let in_side = seen.iter().filter(|r| r.top() >= 52.0 && r.right() <= tokens::LAYOUT_SIDE_W).count();
    let settings = seen.iter().any(|r| r.right() <= tokens::LAYOUT_SIDE_W && r.bottom() > 900.0 - tokens::LAYOUT_SIDE_PAD_Y - ui::SIDE_ROW_H - 1.0);
    assert!(in_title >= 1, "the search trigger was not reached: {seen:?}");
    assert!(in_side >= 5, "only {in_side} sidebar stops: {seen:?}");
    assert!(settings, "the Settings link was not reached");
    let mut buttons: Vec<f32> = Vec::new();
    for r in seen.iter().filter(|r| r.bottom() <= 52.0 && r.width() == crate::chrome::WINDOW_BUTTON) {
        if !buttons.contains(&r.left()) {
            buttons.push(r.left());
        }
    }
    assert_eq!(buttons.len(), 3, "window buttons: {buttons:?}");
    assert!(buttons.windows(2).all(|w| w[0] < w[1]), "window buttons are not reached left to right: {buttons:?}");
}

#[test]
fn the_shell_colour_pairs_read_in_both_casts() {
    let _g = lock();
    for dark in [true, false] {
        theme::set_palette(dark);
        let p = pal();
        let cast = if dark { "dark" } else { "light" };
        let picked = theme::over_ground(p.signal_soft, p.menu_bg);
        for (name, ink, ground) in [
            ("palette pick", p.signal_hi, picked),
            ("palette row", p.text, p.menu_bg),
            ("status text", p.text_2, p.toolbar_bg),
            ("nav text", p.text_2, p.side_bg),
            ("nav on", p.text, theme::over_ground(p.nav_on, p.side_bg)),
            ("crumb", p.text_3, p.titlebar),
            ("title", p.text, p.titlebar),
        ] {
            let c = contrast32(ink, ground);
            assert!(c >= 4.5, "{cast}: {name} reads at {c:.2}");
        }
    }
    theme::set_palette(true);
}

#[test]
fn the_updater_marks_steps_with_icons_and_paints_no_dots() {
    use crate::updater::work::{Event, Step};
    use crate::updater::{Install, Plan};
    let _g = lock();
    let plan = Plan {
        name: "Field Notes".into(),
        slug: "field-notes".into(),
        repo: "NativeCompute/field-notes".into(),
        version: "1.4.0".into(),
        source: "file:///nowhere".into(),
        install: Install::LinuxLocal { bin: std::path::PathBuf::from("/nowhere/field-notes") },
        data: std::env::temp_dir().join(format!("ncf-updater-dots-{}", std::process::id())),
        parent: 0,
        headless: false,
        reopen: false,
    };
    let info = crate::AppInfo { name: "Field Notes", id: "net.nativecompute.fieldnotes", version: "1.3.0", tagline: "", repo: "NativeCompute/field-notes", mark: crate::mark::AppMark::drawn("Field Notes", &[]), formerly: &[] };
    for dark in [true, false] {
        theme::set_palette(dark);
        let mut h = Harness::new(540.0, 340.0);
        theme::apply(&h.ctx);
        let mut window = crate::updater::window::Updater::new(info, plan.clone(), None, std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)));
        let check = |window: &mut crate::updater::window::Updater, h: &mut Harness| {
            let shapes = shapes_of(h, Vec::new(), |ctx| window.ui(ctx));
            for s in &shapes {
                if let egui::epaint::Shape::Circle(c) = s {
                    let d = c.radius * 2.0;
                    assert!(!(2.5..=8.0).contains(&d), "a {d}px dot at {:?}", c.center);
                }
            }
        };
        for step in [Step::Download, Step::Reopen] {
            window.state.apply(Event::Step(step));
            h.frames(2, |ctx| window.ui(ctx));
            check(&mut window, &mut h);
        }
        window.state.apply(Event::Failed("the download is damaged".into()));
        h.frames(2, |ctx| window.ui(ctx));
        check(&mut window, &mut h);
    }
    theme::set_palette(true);
    let _ = std::fs::remove_dir_all(&plan.data);
}
