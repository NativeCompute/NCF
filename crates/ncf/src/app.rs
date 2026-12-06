use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use eframe::egui::{self, Align, Layout, Pos2, Rect, Sense, Stroke, Vec2};

use crate::alerts::{Deck, Tone};
use crate::icons::Icon;
use crate::settings::{self, Look};
use crate::splash::{self, Splash};
use crate::theme::{self, pal};
use crate::update::{self, Status};
use crate::{anim, chrome, platform, tokens, ui, AppInfo};

pub const SIZE: Vec2 = Vec2::new(1320.0, 900.0);
pub const MIN_SIZE: Vec2 = Vec2::new(880.0, 580.0);

// app side here---

pub trait NcfApp {
    fn ui(&mut self, ui: &mut egui::Ui, shell: &mut Shell);
    fn title_extras(&mut self, _ui: &mut egui::Ui, _shell: &mut Shell) {}
    fn settings_tabs(&self) -> Vec<(&'static str, Icon)> {
        Vec::new()
    }
    fn settings_ui(&mut self, _tab: &str, _ui: &mut egui::Ui, _shell: &mut Shell) {}
    fn read_setting(&mut self, _key: &str, _value: &str) {}
    fn write_settings(&self) -> String {
        String::new()
    }
    fn answer(&mut self, _action: &str, _text: Option<String>, _shell: &mut Shell) {}
    fn on_exit(&mut self, _shell: &mut Shell) {}
    fn about(&mut self, _ui: &mut egui::Ui, _shell: &mut Shell) {}
    fn debug_ui(&mut self, _ui: &mut egui::Ui, _shell: &mut Shell) {}
    fn synced_settings(&self) -> &'static [&'static str] {
        &[]
    }
    fn parts(&self, _shell: &Shell) -> Parts {
        Parts::default()
    }
    fn crumb(&self) -> Option<String> {
        None
    }
    fn sidebar(&mut self, _ui: &mut egui::Ui, _shell: &mut Shell) {}
    fn toolbar(&mut self, _left: &mut egui::Ui, _right: &mut egui::Ui, _shell: &mut Shell) {}
    fn inspector(&mut self, _ui: &mut egui::Ui, _shell: &mut Shell) {}
    fn status_bar(&mut self, _left: &mut egui::Ui, _right: &mut egui::Ui, _shell: &mut Shell) {}
    fn palette_items(&mut self, _shell: &Shell) -> Vec<ui::PaletteItem> {
        Vec::new()
    }
    fn run(&mut self, action: &str, shell: &mut Shell) {
        self.answer(action, None, shell);
    }
}

// layout here---

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub sidebar: bool,
    pub toolbar: bool,
    pub inspector: bool,
    pub status: bool,
}

impl Parts {
    pub const ALL: Parts = Parts { sidebar: true, toolbar: true, inspector: true, status: true };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regions {
    pub title: Rect,
    pub sidebar: Option<Rect>,
    pub toolbar: Option<Rect>,
    pub stage: Rect,
    pub inspector: Option<Rect>,
    pub status: Option<Rect>,
}

pub const TOOLBAR_H: f32 = tokens::LAYOUT_CONTROL_SM_H + tokens::LAYOUT_TOOLBAR_PAD_Y * 2.0;

pub fn regions(screen: Rect, parts: Parts) -> Regions {
    let title = Rect::from_min_size(screen.min, Vec2::new(screen.width(), tokens::LAYOUT_TITLEBAR_H));
    let body = Rect::from_min_max(Pos2::new(screen.left(), title.bottom()), screen.max);
    let sidebar = parts.sidebar.then(|| Rect::from_min_size(body.min, Vec2::new(tokens::LAYOUT_SIDE_W.min(body.width()), body.height())));
    let main = Rect::from_min_max(Pos2::new(sidebar.map(|s| s.right()).unwrap_or(body.left()), body.top()), body.max);
    let toolbar = parts.toolbar.then(|| Rect::from_min_size(main.min, Vec2::new(main.width(), TOOLBAR_H)));
    let status = parts.status.then(|| Rect::from_min_max(Pos2::new(main.left(), main.bottom() - tokens::LAYOUT_STATUS_H), main.max));
    let mid = Rect::from_min_max(
        Pos2::new(main.left(), toolbar.map(|t| t.bottom()).unwrap_or(main.top())),
        Pos2::new(main.right(), status.map(|s| s.top()).unwrap_or(main.bottom())),
    );
    let room = screen.width() >= tokens::LAYOUT_INSPECTOR_HIDE_BELOW;
    let inspector = (parts.inspector && room).then(|| Rect::from_min_max(Pos2::new(mid.right() - tokens::LAYOUT_INSPECTOR_W, mid.top()), mid.max));
    let stage = Rect::from_min_max(mid.min, Pos2::new(inspector.map(|i| i.left()).unwrap_or(mid.right()), mid.bottom()));
    Regions { title, sidebar, toolbar, stage, inspector, status }
}

pub fn palette_key() -> egui::KeyboardShortcut {
    crate::keys::shortcut(egui::Modifiers::COMMAND, egui::Key::K)
}

pub fn settings_key() -> egui::KeyboardShortcut {
    crate::keys::shortcut(egui::Modifiers::COMMAND, egui::Key::Comma)
}

// shell here---

pub struct Shell {
    pub info: AppInfo,
    pub look: Look,
    pub deck: Deck<String>,
    pub update: Status,
    pub frame_no: u64,
    pub debug: crate::debug::Debug,
    splash_replay: Option<Status>,
    pub offer: Option<splash::Offer>,
    settings_open: bool,
    settings_tab: String,
    look_dirty: bool,
    save_due: bool,
    update_rx: Option<Receiver<Status>>,
    extra_settings: Vec<(String, String)>,
    palette: ui::PaletteState,
    inspector_shown: bool,
    announce_update: bool,
    #[cfg(feature = "cloud")]
    pub cloud: Option<crate::cloud::Account>,
}

impl Shell {
    pub fn new(info: AppInfo) -> Shell {
        let text = std::fs::read_to_string(settings_path(&info)).unwrap_or_default();
        let look = Look::parse(&text);
        let extra_settings = settings::pairs(&text).into_iter().filter(|(k, _)| !Look::default().clone().read(k, "")).collect();
        Shell {
            info,
            debug: crate::debug::Debug::new(look.debug),
            splash_replay: None,
            offer: None,
            look,
            deck: Deck::default(),
            update: Status::Off,
            frame_no: 0,
            settings_open: false,
            settings_tab: "Appearance".into(),
            look_dirty: true,
            save_due: false,
            update_rx: None,
            extra_settings,
            palette: ui::PaletteState::default(),
            inspector_shown: false,
            announce_update: false,
            #[cfg(feature = "cloud")]
            cloud: None,
        }
    }

    #[cfg(feature = "cloud")]
    pub fn enable_cloud(&mut self, ctx: &egui::Context, cfg: crate::cloud::CloudConfig) -> bool {
        if !cfg.is_set() {
            return false;
        }
        let mut account = crate::cloud::Account::new(self.info, cfg, Some(ctx));
        account.sync_settings = self.look.cloud_sync;
        if account.sync_settings && account.signed_in() {
            account.pull_settings();
        }
        self.cloud = Some(account);
        true
    }

    #[cfg(feature = "cloud")]
    pub fn cloud_client(&self) -> Option<crate::cloud::Client> {
        self.cloud.as_ref().map(|a| a.client())
    }

    pub fn folder(&self) -> PathBuf {
        self.info.folder()
    }

    pub fn say(&mut self, title: &str, body: &str) {
        self.deck.say(title, body, Tone::Info);
    }

    pub fn ok(&mut self, title: &str, body: &str) {
        self.deck.ok(title, body);
    }

    pub fn warn(&mut self, title: &str, body: &str) {
        self.deck.warn(title, body);
    }

    pub fn offer(&mut self, title: &str, body: &str, label: &str, action: &str) {
        self.deck.offer(title, body, Tone::Info, label, action.to_string());
    }

    pub fn ask(&mut self, title: &str, body: &str, yes: &str, danger: bool, action: &str) {
        let tone = if danger { Tone::Danger } else { Tone::Info };
        self.deck.ask(title, body, yes, tone, action.to_string());
    }

    pub fn open_url(&self, url: &str) {
        platform::open(url);
    }

    pub fn open_settings(&mut self, tab: &str) {
        self.settings_open = true;
        self.settings_tab = tab.to_string();
    }

    pub fn settings_open(&self) -> bool {
        self.settings_open
    }

    pub fn open_palette(&mut self) {
        if !self.deck.asking() && self.offer.is_none() {
            self.settings_open = false;
            self.palette.open();
        }
    }

    pub fn open_palette_with(&mut self, query: &str) {
        self.open_palette();
        if self.palette.open {
            self.palette.query = query.to_string();
        }
    }

    pub fn palette_open(&self) -> bool {
        self.palette.open
    }

    pub fn inspector_shown(&self) -> bool {
        self.inspector_shown
    }

    pub fn set_light(&mut self, light: bool) {
        self.set_appearance(crate::settings::Appearance::from_light_mode(light));
    }

    pub fn set_appearance(&mut self, a: crate::settings::Appearance) {
        self.look.set_appearance(a);
        self.look_dirty = true;
        self.save_due = true;
    }

    pub fn save_settings(&mut self) {
        self.save_due = true;
    }

    pub fn update_plan(&self) -> Option<crate::updater::Plan> {
        let Status::Newer(r) = &self.update else {
            return None;
        };
        crate::updater::Plan::for_release(&self.info, &r.version, self.folder())
    }

    pub fn update_now(&mut self, ctx: &egui::Context) -> bool {
        let Some(plan) = self.update_plan() else {
            return false;
        };
        match crate::updater::start(&plan) {
            Ok(()) => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                true
            }
            Err(e) => {
                self.warn("Couldn't start the update", &e);
                false
            }
        }
    }

    pub fn offer_for_update(&self) -> Option<splash::Offer> {
        let Status::Newer(r) = &self.update else {
            return None;
        };
        if r.version.trim() == self.look.skipped_update.trim() {
            return None;
        }
        Some(splash::Offer::new(&r.version, self.update_plan().is_some()).with_art(r.art.clone()))
    }

    pub fn answer_offer(&mut self, ctx: &egui::Context, choice: splash::Choice) {
        match choice {
            splash::Choice::UpdateNow(_) => {
                self.update_now(ctx);
            }
            splash::Choice::Download(_) => self.open_url(&update::releases_latest(self.info.repo)),
            splash::Choice::Skip(version) => {
                self.look.skipped_update = version;
                self.save_due = true;
            }
            splash::Choice::Open(url) => self.open_url(&url),
            splash::Choice::NotNow => {}
        }
    }

    pub fn check_for_updates(&mut self) {
        if !self.info.repo.is_empty() {
            self.update_rx = Some(update::spawn(self.info.repo, self.info.version));
            self.update = Status::Checking;
        }
    }
}

pub fn settings_path(info: &AppInfo) -> PathBuf {
    info.folder().join("settings.conf")
}

// runner here---

struct Runner<A: NcfApp> {
    app: A,
    shell: Shell,
    splash: Option<Splash>,
    settled: bool,
    replaying: bool,
}

pub fn viewport(info: &AppInfo, size: Vec2, min: Vec2) -> egui::ViewportBuilder {
    let builder = egui::ViewportBuilder::default()
        .with_title(info.name)
        .with_icon(std::sync::Arc::new(info.mark.icon_data(128)))
        .with_app_id(info.id)
        .with_drag_and_drop(true)
        .with_inner_size(size)
        .with_min_inner_size(min);
    chrome::viewport(builder, crate::OS)
}

pub fn first_size(splash: bool, os: crate::Os) -> (Vec2, Vec2) {
    if splash && splash::own_window(os) {
        (splash::CARD, splash::CARD)
    } else {
        (SIZE, MIN_SIZE)
    }
}

pub fn run<A: NcfApp + 'static>(info: AppInfo, make: impl FnOnce(&egui::Context, &mut Shell) -> A + 'static) -> eframe::Result<()> {
    run_with(Shell::new(info), make)
}

pub fn renderers() -> Vec<eframe::Renderer> {
    #[cfg(target_os = "macos")]
    return vec![eframe::Renderer::Wgpu, eframe::Renderer::Glow];
    #[cfg(not(target_os = "macos"))]
    return vec![eframe::Renderer::Glow];
}

pub fn run_with<A: NcfApp + 'static>(shell: Shell, make: impl FnOnce(&egui::Context, &mut Shell) -> A + 'static) -> eframe::Result<()> {
    let info = shell.info;
    let wants_splash = shell.look.splash && shell.look.animations;
    let (size, min) = first_size(wants_splash, crate::OS);
    let waiting = std::rc::Rc::new(std::cell::RefCell::new(Some((shell, make))));
    let mut outcome = Ok(());
    for renderer in renderers() {
        let options = eframe::NativeOptions {
            viewport: viewport(&info, size, min),
            renderer,
            centered: chrome::native_frame(crate::OS),
            ..Default::default()
        };
        let parts = waiting.clone();
        outcome = eframe::run_native(
            info.name,
            options,
            Box::new(move |cc| {
                let (mut shell, make) = parts.borrow_mut().take().ok_or("the app had already started")?;
                let app = start(&cc.egui_ctx, &mut shell, make);
                let splash = if wants_splash { Some(Splash::for_os(info, crate::OS)) } else { None };
                Ok(Box::new(Runner { app, shell, splash, settled: false, replaying: false }))
            }),
        );
        if outcome.is_ok() || waiting.borrow().is_none() {
            break;
        }
        if let Err(e) = &outcome {
            eprintln!("{}: the {renderer} renderer could not start ({e}); trying the next one", info.name);
        }
    }
    outcome
}

pub fn start<A: NcfApp>(ctx: &egui::Context, shell: &mut Shell, make: impl FnOnce(&egui::Context, &mut Shell) -> A) -> A {
    theme::install_fonts(ctx);
    theme::set_palette(theme::wants_dark(ctx, shell.look.appearance));
    theme::apply(ctx);
    anim::set_enabled(shell.look.animations);
    ctx.set_zoom_factor(shell.look.font_scale);
    let mut app = make(ctx, shell);
    for (k, v) in std::mem::take(&mut shell.extra_settings) {
        app.read_setting(&k, &v);
    }
    if shell.look.check_updates {
        shell.check_for_updates();
    }
    app
}

impl<A: NcfApp> eframe::App for Runner<A> {
    fn update(&mut self, ctx: &egui::Context, window: &mut eframe::Frame) {
        chrome::system_corners(window);
        if let Some(status) = self.shell.splash_replay.take() {
            let mut s = Splash::inline(self.shell.info);
            if let Status::Newer(r) = &status {
                s.set_offer(splash::Offer::new(&r.version, false).with_art(r.art.clone()));
            }
            s.set_status(status);
            self.splash = Some(s);
            self.replaying = true;
        }
        let own_window = self.splash.as_ref().map(|s| !s.is_inline()).unwrap_or(false);
        if !own_window && !self.settled {
            self.settled = splash::settle(ctx, SIZE);
        }
        if let Some(s) = self.splash.as_mut() {
            if !self.replaying {
                s.set_status(self.shell.update.clone());
                if s.wants_offer() {
                    if let Some(offer) = self.shell.offer.take() {
                        s.set_offer(offer);
                    }
                }
            }
            let showing = s.show(ctx);
            if let Some(choice) = s.take_choice() {
                if !self.replaying {
                    self.shell.answer_offer(ctx, choice);
                }
            }
            if showing {
                if own_window && self.shell.frame_no < 3 {
                    splash::centre(ctx, splash::CARD);
                }
            } else {
                self.splash = None;
                self.replaying = false;
                if own_window {
                    let size = chrome::fit(SIZE, ctx.input(|i| i.viewport().monitor_size), crate::OS);
                    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(MIN_SIZE));
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                    splash::centre(ctx, size);
                }
            }
        }
        if self.splash.is_none() {
            if let Some(offer) = self.shell.offer.clone() {
                if let Some(choice) = splash::prompt(ctx, &self.shell.info, &offer) {
                    self.shell.offer = None;
                    self.shell.answer_offer(ctx, choice);
                }
            }
        }
        frame(ctx, &mut self.app, &mut self.shell);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        chrome::clear_color(crate::OS, pal().void)
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.on_exit(&mut self.shell);
        let text = format!("{}{}", self.shell.look.write(), self.app.write_settings());
        let _ = platform::write_atomic(&settings_path(&self.shell.info), text.as_bytes());
    }
}

pub fn frame<A: NcfApp>(ctx: &egui::Context, app: &mut A, shell: &mut Shell) {
    shell.frame_no = shell.frame_no.wrapping_add(1);
    theme::follow(ctx, shell.look.appearance);
    if shell.look_dirty {
        theme::set_palette(theme::wants_dark(ctx, shell.look.appearance));
        theme::apply(ctx);
        anim::set_enabled(shell.look.animations);
        ctx.set_zoom_factor(shell.look.font_scale);
        shell.look_dirty = false;
    }
    if let Some(rx) = &shell.update_rx {
        if let Ok(status) = rx.try_recv() {
            shell.update_rx = None;
            if std::mem::take(&mut shell.announce_update) {
                match &status {
                    Status::Latest => shell.ok("You have the latest version", &format!("{} {}", shell.info.name, shell.info.version)),
                    Status::Failed => shell.warn("Couldn't check for updates", "Check your connection, then try again."),
                    _ => {}
                }
            }
            shell.update = status;
            shell.offer = shell.offer_for_update();
        }
    }

    #[cfg(feature = "cloud")]
    cloud_frame(app, shell);

    chrome::backdrop(ctx, pal().void);
    chrome::resize_handles(ctx);

    let parts = app.parts(shell);
    let r = regions(ctx.screen_rect(), parts);
    shell.inspector_shown = r.inspector.is_some();
    egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
        paint_regions(ui.painter(), &r);
        chrome::window_outline(ui.painter());
        let info = shell.info;
        let crumb = app.crumb();
        let mut open_settings = false;
        let mut open_palette = false;
        let mut title = region_ui(ui, r.title, Layout::left_to_right(Align::Center));
        chrome::title_bar_with(
            &mut title,
            ctx,
            &info,
            crumb.as_deref(),
            |ui| {
                let w = ui.available_width();
                let chord = crate::keys::label(&palette_key());
                if ui::search_trigger(ui, w, "Search or jump to\u{2026}", &chord).clicked() {
                    open_palette = true;
                }
            },
            |ui| {
                if !parts.sidebar && ui::icon_button_chord(ui, Icon::Settings, "Settings", &settings_key(), ui::ICON_BUTTON_SM) {
                    open_settings = true;
                }
                app.title_extras(ui, shell);
                shell.debug.tag(ui);
            },
        );
        if let Some(rect) = r.sidebar {
            if sidebar(ui, rect, app, shell) {
                open_settings = true;
            }
        }
        if let Some(rect) = r.toolbar {
            let inner = Rect::from_min_max(rect.min, rect.max - Vec2::new(0.0, tokens::LINE)).shrink2(Vec2::new(tokens::LAYOUT_TOOLBAR_PAD_X, tokens::LAYOUT_TOOLBAR_PAD_Y));
            let mut left = region_ui(ui, inner, Layout::left_to_right(Align::Center));
            let mut right = region_ui(ui, inner, Layout::right_to_left(Align::Center));
            left.spacing_mut().item_spacing.x = TOOLBAR_GAP;
            right.spacing_mut().item_spacing.x = TOOLBAR_GAP;
            app.toolbar(&mut left, &mut right, shell);
        }
        let mut stage = region_ui(ui, r.stage, Layout::top_down(Align::Min));
        app.ui(&mut stage, shell);
        if let Some(rect) = r.inspector {
            let inner = Rect::from_min_max(rect.min + Vec2::new(tokens::LINE, 0.0), rect.max).shrink(tokens::LAYOUT_INSPECTOR_PAD);
            let mut ins = region_ui(ui, inner, Layout::top_down(Align::Min));
            ins.spacing_mut().item_spacing.y = tokens::LAYOUT_INSPECTOR_PAD;
            app.inspector(&mut ins, shell);
        }
        if let Some(rect) = r.status {
            let inner = Rect::from_min_max(rect.min + Vec2::new(0.0, tokens::LINE), rect.max).shrink2(Vec2::new(tokens::LAYOUT_TOOLBAR_PAD_X, 0.0));
            let mut left = region_ui(ui, inner, Layout::left_to_right(Align::Center));
            let mut right = region_ui(ui, inner, Layout::right_to_left(Align::Center));
            left.spacing_mut().item_spacing.x = ui::STATUS_GAP;
            right.spacing_mut().item_spacing.x = ui::STATUS_GAP;
            app.status_bar(&mut left, &mut right, shell);
        }
        if open_settings {
            shell.settings_open = !shell.settings_open;
        }
        if open_palette {
            shell.open_palette();
        }
    });

    if ctx.input_mut(|i| i.consume_shortcut(&settings_key())) {
        shell.settings_open = !shell.settings_open;
    }
    if ctx.input_mut(|i| i.consume_shortcut(&palette_key())) {
        if shell.palette.open {
            shell.palette.close();
        } else {
            shell.open_palette();
        }
    }
    if shell.palette.open {
        let mut items = app.palette_items(shell);
        items.extend(ncf_items(shell));
        let mut palette = std::mem::take(&mut shell.palette);
        let chosen = ui::palette(ctx, &mut palette, &items);
        shell.palette = palette;
        if let Some(action) = chosen {
            if !run_ncf(ctx, shell, &action) {
                app.run(&action, shell);
            }
        }
    }
    if shell.settings_open {
        settings_window(ctx, app, shell);
    }
    let mut debug = std::mem::take(&mut shell.debug);
    let requests = debug.panel(ctx, SIZE, |ui, _| app.debug_ui(ui, shell));
    shell.debug = debug;
    for request in requests {
        apply_debug(ctx, shell, &request);
    }
    if let Some(answer) = shell.deck.show(ctx) {
        if answer.action == "ncf-debug-update" {
            shell.update_now(ctx);
        } else if answer.action.starts_with("ncf-cloud-") {
            #[cfg(feature = "cloud")]
            if let Some(a) = shell.cloud.as_mut() {
                a.answer(&answer.action);
            }
        } else {
            app.answer(&answer.action, answer.text, shell);
        }
    }

    if shell.save_due {
        shell.save_due = false;
        let text = format!("{}{}", shell.look.write(), app.write_settings());
        if let Err(e) = platform::write_atomic(&settings_path(&shell.info), text.as_bytes()) {
            shell.warn("Could not save settings", &e.to_string());
        }
        #[cfg(feature = "cloud")]
        if let Some(a) = shell.cloud.as_mut() {
            a.push_settings(&crate::cloud::view::synced_text(&text, app.synced_settings()));
        }
    }
}

#[cfg(feature = "cloud")]
fn cloud_frame<A: NcfApp>(app: &mut A, shell: &mut Shell) {
    let Some(a) = shell.cloud.as_mut() else {
        return;
    };
    a.poll();
    let notices = a.take_notices();
    let asks = a.take_asks();
    let urls = a.take_urls();
    let pulled = a.take_pulled_settings();
    let sync = a.sync_settings;
    for (title, body, tone) in notices {
        shell.deck.say(&title, &body, tone);
    }
    for q in asks {
        shell.ask(&q.title, &q.body, &q.yes, q.danger, &q.action);
    }
    for u in urls {
        match u.strip_prefix("ncf:settings:") {
            Some(tab) => shell.open_settings(tab),
            None => platform::open(&u),
        }
    }
    if sync != shell.look.cloud_sync {
        shell.look.cloud_sync = sync;
        shell.save_due = true;
    }
    if let Some(text) = pulled {
        let keys = app.synced_settings();
        let mut look = shell.look.clone();
        crate::cloud::view::apply_synced(
            &text,
            |k, v| {
                if !look.read(k, v) {
                    app.read_setting(k, v);
                }
            },
            keys,
        );
        shell.look = look;
        shell.look_dirty = true;
        shell.save_due = true;
    }
}

pub fn apply_debug(ctx: &egui::Context, shell: &mut Shell, request: &crate::debug::Request) {
    use crate::debug::Request;
    if crate::debug::apply(ctx, &mut shell.debug, request) {
        if *request == Request::Off {
            shell.look.debug = false;
            shell.save_due = true;
            shell.say("Debug mode off", "Turn it on again the same way.");
        }
        return;
    }
    match request {
        Request::FakeUpdate => {
            let version = crate::debug::next_version(shell.info.version);
            shell.update = Status::Newer(update::Release { version: version.clone(), url: update::releases_page(shell.info.repo), art: None });
            shell.offer = Some(splash::Offer::new(&version, shell.update_plan().is_some()));
        }
        Request::UpdaterDemo(demo) => match crate::updater::start_demo(*demo) {
            Ok(()) => shell.say("Updater demo", "It opens in its own window. Nothing is installed."),
            Err(e) => shell.warn("Couldn't open the updater demo", &e),
        },
        Request::UpdateFrom { dir, version } => {
            std::env::set_var("NCF_UPDATE_SOURCE", format!("file://{}", dir.trim_end_matches(['/', '\\'])));
            shell.update = Status::Newer(update::Release { version: version.clone(), url: String::new(), art: None });
            let body = format!("{} closes and installs {version} from {dir}.", shell.info.name);
            shell.ask(&format!("Update to {version} from this folder?"), &body, "Update now", false, "ncf-debug-update");
        }
        Request::Splash(status) => shell.splash_replay = Some(status.clone()),
        Request::Notice(tone) => {
            let (title, body) = crate::debug::notice(*tone);
            shell.deck.say(title, body, *tone);
        }
        Request::Confirm => shell.ask("A confirm card", "This is how a question looks. Nothing happens either way.", "Fine", false, "ncf-debug-confirm"),
        Request::Crash => {
            let text = format!("{} hit a test error from debug mode. Nothing is wrong.", shell.info.name);
            let log = crate::debug::crash_report(&shell.info, &text);
            shell.say("Crash report", &format!("Written to {}", log.display()));
        }
        Request::TextScale(step) => {
            shell.look.font_scale = (shell.look.font_scale + step).clamp(0.8, 1.4);
            shell.look_dirty = true;
            shell.save_due = true;
        }
        Request::Light(light) => shell.set_light(*light),
        Request::Appearance(a) => shell.set_appearance(*a),
        Request::Animations(on) => {
            shell.look.animations = *on;
            shell.look_dirty = true;
            shell.save_due = true;
        }
        _ => {}
    }
}

// shell regions here---

pub const TOOLBAR_GAP: f32 = 8.0;
pub const ACCOUNT_H: f32 = 44.0;
const FOOT_GAP: f32 = 10.0;

fn region_ui(ui: &mut egui::Ui, rect: Rect, layout: Layout) -> egui::Ui {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(layout));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

pub fn paint_regions(painter: &egui::Painter, r: &Regions) {
    let p = pal();
    let line = Stroke::new(tokens::LINE, p.line);
    let h = |y: f32, a: f32, b: f32| painter.line_segment([Pos2::new(a, y), Pos2::new(b, y)], line);
    let v = |x: f32, a: f32, b: f32| painter.line_segment([Pos2::new(x, a), Pos2::new(x, b)], line);
    painter.rect_filled(r.stage, egui::Rounding::ZERO, p.stage);
    painter.rect_filled(r.title, egui::Rounding::ZERO, p.titlebar);
    h(r.title.bottom() - 0.5, r.title.left(), r.title.right());
    if let Some(s) = r.sidebar {
        painter.rect_filled(s, egui::Rounding::ZERO, p.side_bg);
        v(s.right() - 0.5, s.top(), s.bottom());
    }
    if let Some(t) = r.toolbar {
        painter.rect_filled(t, egui::Rounding::ZERO, p.toolbar_bg);
        h(t.bottom() - 0.5, t.left(), t.right());
    }
    if let Some(i) = r.inspector {
        painter.rect_filled(i, egui::Rounding::ZERO, p.side_bg);
        v(i.left() + 0.5, i.top(), i.bottom());
    }
    if let Some(s) = r.status {
        painter.rect_filled(s, egui::Rounding::ZERO, p.toolbar_bg);
        h(s.top() + 0.5, s.left(), s.right());
    }
}

pub struct AccountLine {
    pub initials: String,
    pub name: String,
    pub caption: String,
    pub hue: usize,
}

pub fn initials_of(name: &str) -> String {
    let letters: String = name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect();
    if letters.is_empty() {
        "?".into()
    } else {
        letters.to_uppercase()
    }
}

#[cfg(feature = "cloud")]
fn account_line(shell: &Shell) -> Option<AccountLine> {
    let a = shell.cloud.as_ref()?;
    if !a.signed_in() {
        return None;
    }
    let me = a.me.as_ref()?;
    let name = if me.display_name.trim().is_empty() { me.email.clone() } else { me.display_name.clone() };
    let caption = if me.plan.name.trim().is_empty() { me.email.clone() } else { format!("{} plan", me.plan.name) };
    Some(AccountLine { initials: initials_of(&name.replace(['@', '.'], " ")), name, caption, hue: me.avatar_hue.rem_euclid(4) as usize })
}

#[cfg(not(feature = "cloud"))]
fn account_line(_shell: &Shell) -> Option<AccountLine> {
    None
}

pub fn sidebar_foot_h(account: bool) -> f32 {
    tokens::LINE + FOOT_GAP + ui::SIDE_ROW_H + if account { 4.0 + ACCOUNT_H } else { 0.0 }
}

fn sidebar<A: NcfApp>(ui: &mut egui::Ui, rect: Rect, app: &mut A, shell: &mut Shell) -> bool {
    let p = pal();
    let mut open_settings = false;
    let inner = Rect::from_min_max(rect.min, rect.max - Vec2::new(tokens::LINE, 0.0)).shrink2(Vec2::new(tokens::LAYOUT_SIDE_PAD_X, tokens::LAYOUT_SIDE_PAD_Y));
    let account = account_line(shell);
    let foot_h = sidebar_foot_h(account.is_some());
    let foot_top = inner.bottom() - foot_h;
    let top = Rect::from_min_max(inner.min, Pos2::new(inner.right(), foot_top - FOOT_GAP));
    let mut t = region_ui(ui, top, Layout::top_down(Align::Min));
    egui::ScrollArea::vertical().id_salt("ncf-sidebar").auto_shrink([false, false]).show(&mut t, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        app.sidebar(ui, shell);
    });
    ui.painter().line_segment([Pos2::new(rect.left(), foot_top + 0.5), Pos2::new(rect.right() - tokens::LINE, foot_top + 0.5)], Stroke::new(tokens::LINE, p.line));
    let foot = Rect::from_min_max(Pos2::new(inner.left(), foot_top + tokens::LINE + FOOT_GAP), inner.max);
    let mut f = region_ui(ui, foot, Layout::top_down(Align::Min));
    f.spacing_mut().item_spacing.y = 4.0;
    let link = ui::side_link(&mut f, Icon::Settings, "Settings", None, shell.settings_open);
    if ui::tip(link, "Settings", Some(&settings_key())).clicked() {
        open_settings = true;
    }
    if let Some(a) = account {
        let (row, resp) = f.allocate_exact_size(Vec2::new(f.available_width(), ACCOUNT_H), Sense::click());
        let hot = anim::ease(f.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
        ui::nav_fill(f.painter(), row, theme::R_XS, hot, 0.0);
        let av = Rect::from_center_size(Pos2::new(row.left() + 6.0 + ui::AVATAR * 0.5, row.center().y), Vec2::splat(ui::AVATAR));
        ui::avatar(f.painter(), av, &a.initials, a.hue);
        let x = av.right() + 10.0;
        let room = row.right() - x - 6.0;
        let nf = theme::font_bold(theme::T_SM);
        let cf = theme::font(theme::T_CAP);
        f.painter().text(Pos2::new(x, row.center().y - 1.0), egui::Align2::LEFT_BOTTOM, ui::elide_to_width(f.ctx(), &a.name, nf.clone(), 0.0, room), nf, p.text);
        f.painter().text(Pos2::new(x, row.center().y + 1.0), egui::Align2::LEFT_TOP, ui::elide_to_width(f.ctx(), &a.caption, cf.clone(), 0.0, room), cf, p.text_3);
        ui::focus(&f, &resp, row, theme::R_XS);
        ui::pointing(&f, &resp);
        if ui::tip(resp, "Account", None).clicked() {
            shell.open_settings("Account");
        }
    }
    open_settings
}

pub fn ncf_items(shell: &Shell) -> Vec<ui::PaletteItem> {
    let mut v = vec![ui::PaletteItem::new("App", "Open settings", "ncf-settings").chord(Some(settings_key()))];
    v.push(ui::PaletteItem::new("App", if pal().dark { "Switch to light" } else { "Switch to dark" }, "ncf-cast"));
    if !shell.info.repo.is_empty() {
        v.push(ui::PaletteItem::new("App", "Check for updates", "ncf-check-updates"));
    }
    v.push(ui::PaletteItem::new("App", &format!("About {}", shell.info.name), "ncf-about"));
    v
}

pub fn run_ncf(_ctx: &egui::Context, shell: &mut Shell, action: &str) -> bool {
    match action {
        "ncf-settings" => shell.open_settings("Appearance"),
        "ncf-cast" => shell.set_light(pal().dark),
        "ncf-check-updates" => {
            shell.announce_update = true;
            shell.check_for_updates();
        }
        "ncf-about" => shell.open_settings("About"),
        _ => return false,
    }
    true
}

// settings window here---

fn settings_window<A: NcfApp>(ctx: &egui::Context, app: &mut A, shell: &mut Shell) {
    let p = pal();
    let t = anim::ease(ctx, "ncf-settings-rise", true, crate::tokens::MOTION_SLOW);
    if ui::scrim(ctx, "ncf-settings-scrim", t) || ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !shell.deck.asking() {
        shell.settings_open = false;
        return;
    }
    let screen = ctx.screen_rect();
    let size = Vec2::new((screen.width() - 80.0).clamp(560.0, 780.0), (screen.height() - 80.0).clamp(420.0, 620.0));
    let rect = Rect::from_center_size(screen.center(), size * (0.97 + 0.03 * t));

    let mut tabs: Vec<(&str, Icon)> = vec![("Appearance", Icon::Palette)];
    #[cfg(feature = "cloud")]
    if shell.cloud.is_some() {
        tabs.push(("Account", Icon::Cloud));
        tabs.push(("Organizations", Icon::Users));
    }
    let extra = app.settings_tabs();
    tabs.extend(extra.iter().copied());
    tabs.push(("About", Icon::Info));
    let current = tabs.iter().position(|(n, _)| *n == shell.settings_tab).unwrap_or(0);

    egui::Area::new(egui::Id::new("ncf-settings"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_opacity(0.2 + 0.8 * t);
            let (win, _) = ui.allocate_exact_size(rect.size(), Sense::click());
            let round = egui::Rounding::same(theme::R_XL);
            theme::shadow(ui.painter(), win, theme::R_XL, theme::Lift::Lift);
            ui.painter().rect_filled(win, round, p.menu_bg);
            ui.painter().rect_stroke(win.shrink(0.5), round, Stroke::new(crate::tokens::LINE, p.line_strong));

            let head_h = ui::DIALOG_HEAD.y * 2.0 + ui::ICON_BUTTON_SM;
            let head = Rect::from_min_size(win.min, Vec2::new(win.width(), head_h));
            let mut h = ui.new_child(egui::UiBuilder::new().max_rect(head.shrink2(Vec2::new(ui::DIALOG_HEAD.x, 0.0))).layout(Layout::left_to_right(Align::Center)));
            let title = theme::type_galley(ctx, "Settings", crate::tokens::TYPE_DIALOG, p.text);
            let (tr, _) = h.allocate_exact_size(title.rect.size(), Sense::hover());
            h.painter().galley(tr.min, title, p.text);
            h.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui::icon_button(ui, Icon::Close, "Close · Esc", ui::ICON_BUTTON_SM) {
                    shell.settings_open = false;
                }
            });
            ui.painter().line_segment([Pos2::new(win.left(), head.bottom() - 0.5), Pos2::new(win.right(), head.bottom() - 0.5)], Stroke::new(crate::tokens::LINE, p.line));

            let nav = Rect::from_min_max(Pos2::new(win.left() + 14.0, head.bottom() + 14.0), Pos2::new(win.left() + 14.0 + ui::SETTINGS_NAV_W, win.bottom() - 14.0));
            let mut n = ui.new_child(egui::UiBuilder::new().max_rect(nav).layout(Layout::top_down(Align::Min)));
            if let Some(k) = ui::vertical_tabs(&mut n, &tabs, current) {
                shell.settings_tab = tabs[k].0.to_string();
            }
            ui.painter().text(
                Pos2::new(nav.left() + 10.0, nav.bottom() - 8.0),
                egui::Align2::LEFT_CENTER,
                format!("{} {}", shell.info.name, shell.info.version),
                theme::font(theme::T_CAP),
                p.text_3,
            );
            let split = nav.right() + 14.0;
            ui.painter().line_segment([Pos2::new(split + 0.5, head.bottom()), Pos2::new(split + 0.5, win.bottom() - theme::R_XL)], Stroke::new(crate::tokens::LINE, p.line));

            let pane = Rect::from_min_max(Pos2::new(split + 1.0, head.bottom()), Pos2::new(win.right(), win.bottom() - 6.0));
            let mut pane_ui = ui.new_child(egui::UiBuilder::new().max_rect(pane.shrink2(Vec2::new(crate::tokens::LAYOUT_DIALOG_PAD, 18.0))).layout(Layout::top_down(Align::Min)));
            let name = tabs[current].0;
            let g = theme::type_galley(ctx, name, crate::tokens::TYPE_SECTION, p.text);
            let (nr, _) = pane_ui.allocate_exact_size(g.rect.size(), Sense::hover());
            pane_ui.painter().galley(nr.min, g, p.text);
            pane_ui.add_space(4.0);
            egui::ScrollArea::vertical().id_salt(("ncf-settings-pane", current)).auto_shrink([false, false]).show(&mut pane_ui, |ui| {
                ui.set_max_width(ui.available_width() - 14.0);
                match name {
                    "Appearance" => appearance(ui, shell),
                    "About" => about(ui, app, shell),
                    #[cfg(feature = "cloud")]
                    "Account" if shell.cloud.is_some() => {
                        if let Some(a) = shell.cloud.as_mut() {
                            a.account_ui(ui);
                        }
                    }
                    #[cfg(feature = "cloud")]
                    "Organizations" if shell.cloud.is_some() => {
                        if let Some(a) = shell.cloud.as_mut() {
                            a.orgs_ui(ui);
                        }
                    }
                    other => app.settings_ui(other, ui, shell),
                }
                ui.add_space(8.0);
            });
        });
}

pub use crate::settings::APPEARANCE_NOTE;

fn appearance(ui: &mut egui::Ui, shell: &mut Shell) {
    let before = shell.look.clone();
    ui::section(ui, "Appearance");
    let all = crate::settings::Appearance::ALL;
    let labels: Vec<&str> = all.iter().map(|a| a.label()).collect();
    let now = all.iter().position(|a| *a == shell.look.appearance).unwrap_or(0);
    if let Some(k) = ui::tabs(ui, &labels, now) {
        shell.look.set_appearance(all[k]);
    }
    ui.add_space(4.0);
    ui::caption(ui, APPEARANCE_NOTE);
    ui::separator(ui);
    ui::section(ui, "Motion");
    let mut v = shell.look.animations;
    if ui::toggle_row(ui, "Animations", "Every transition in the app, at once.", &mut v) {
        shell.look.animations = v;
    }
    let mut s = shell.look.splash;
    if ui::toggle_row(ui, "Splash screen", "The card the app opens on.", &mut s) {
        shell.look.splash = s;
    }
    ui.add_space(6.0);
    ui.label(egui::RichText::new(format!("Interface size · {:.0}%", shell.look.font_scale * 100.0)).font(theme::font_med(theme::T_SM)).color(pal().text));
    let mut fs = shell.look.font_scale;
    if ui::slider(ui, &mut fs, 0.8..=1.4) {
        shell.look.font_scale = (fs * 20.0).round() / 20.0;
    }
    if shell.look != before {
        shell.look_dirty = true;
        shell.save_due = true;
    }
}

fn about<A: NcfApp>(ui: &mut egui::Ui, app: &mut A, shell: &mut Shell) {
    let p = pal();
    ui::section(ui, shell.info.name);
    let version = ui.label(egui::RichText::new(format!("Version {}", shell.info.version)).font(theme::font(theme::T_CAP)).color(p.text_3));
    if shell.debug.knock(ui, version.rect) {
        shell.look.debug = shell.debug.on;
        shell.save_due = true;
        if shell.debug.on {
            shell.say("Debug mode on", "The DEBUG tag in the title bar opens its panel.");
        } else {
            shell.say("Debug mode off", "Turn it on again the same way.");
        }
    }
    if !shell.info.tagline.is_empty() {
        ui::body(ui, shell.info.tagline);
    }
    app.about(ui, shell);
    if !shell.info.repo.is_empty() {
        ui::separator(ui);
        ui::section(ui, "Updates");
        let mut v = shell.look.check_updates;
        if ui::toggle_row(
            ui,
            "Check for updates on launch",
            "Asks GitHub once whether a newer version is out. Nothing is downloaded or installed by itself.",
            &mut v,
        ) {
            shell.look.check_updates = v;
            shell.save_due = true;
        }
        let line = match &shell.update {
            Status::Off | Status::Newer(_) => None,
            Status::Checking => Some("Checking…".to_string()),
            Status::Latest => Some(format!("{} {} is the latest version.", shell.info.name, shell.info.version)),
            Status::Failed => Some("Could not reach GitHub to check.".to_string()),
        };
        if let Some(line) = line {
            ui::caption(ui, &line);
        }
        if let Status::Newer(r) = shell.update.clone() {
            if shell.update_plan().is_some() {
                if ui::link(ui, &format!("{} {} is out — update now", shell.info.name, r.version)) {
                    shell.update_now(ui.ctx());
                }
            } else if ui::link(ui, &format!("{} {} is out — download it", shell.info.name, r.version)) {
                shell.open_url(&r.url);
            }
        }
        if ui::link(ui, "All releases") {
            shell.open_url(&update::releases_page(shell.info.repo));
        }
    }
    ui::separator(ui);
    ui::section(ui, "Made by");
    ui.add_space(2.0);
    if ui::logo_link(ui, (theme::T_H * 1.25).round(), p.text) {
        shell.open_url(crate::tokens::BRAND_URL);
    }
}
