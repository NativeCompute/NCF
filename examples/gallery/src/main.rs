use ncf::app::{self, Shell};
use ncf::mark;
use ncf::prelude::*;
use ncf::tokens;

use egui::{Align, Layout, Pos2, Rect, Sense, Stroke, Vec2};

pub const MARK: AppMark = AppMark::drawn("Gallery", &[slab((0.24, 0.83), (0.46, 0.17)), line((0.56, 0.83), (0.78, 0.17)), line((0.7, 0.83), (0.92, 0.17))]);

pub const INFO: AppInfo = AppInfo {
    name: "NCF Gallery",
    id: "net.nativecompute.NcfGallery",
    version: ncf::VERSION,
    tagline: "Every NCF component",
    repo: "",
    mark: MARK,
    formerly: &[],
};

const SECTIONS: [(&str, Icon); 10] = [
    ("Mesh", Icon::Star4),
    ("Type", Icon::Heading),
    ("Controls", Icon::Check),
    ("Surfaces", Icon::Layers),
    ("Colour", Icon::Palette),
    ("Icons", Icon::Grid),
    ("Marks", Icon::Star4),
    ("Notices", Icon::Info),
    ("Motion", Icon::Refresh),
    ("Cloud", Icon::Cloud),
];

struct Gallery {
    section: usize,
    name: String,
    note: String,
    on: bool,
    off: bool,
    level: f32,
    seg: usize,
    tab: usize,
    menu_open: bool,
    menu_pick: String,
    opened_on: u64,
    email: String,
    busy: bool,
    dialog: bool,
    row: usize,
    scene: usize,
    moved: bool,
    cloud: Option<ncf::cloud::fake::Demo>,
    cloud_part: String,
    scroll: Option<f32>,
    jump: Option<f32>,
    size: Option<Vec2>,
    outline: Outline,
    kit: Kit,
}

struct Kit {
    view: usize,
    sort: usize,
    size: usize,
    open: Option<&'static str>,
    opened_on: u64,
    title: String,
    search: String,
    email: String,
    sync: bool,
    sounds: bool,
}

impl Default for Kit {
    fn default() -> Kit {
        Kit { view: 0, sort: 0, size: 0, open: None, opened_on: 0, title: "Quarterly plan".into(), search: String::new(), email: "you@".into(), sync: true, sounds: false }
    }
}

const SORTS: [(&str, egui::Key); 4] = [("Newest first", egui::Key::Num1), ("Oldest first", egui::Key::Num2), ("A to Z", egui::Key::Num3), ("Starred", egui::Key::Num4)];
const PAGE_SIZES: [&str; 2] = ["US Letter", "A4"];

impl Gallery {
    fn new(section: usize) -> Gallery {
        Gallery {
            section,
            name: "Ledger".into(),
            note: String::new(),
            on: true,
            off: false,
            level: 0.6,
            seg: 0,
            tab: 1,
            menu_open: false,
            menu_pick: "Newest first".into(),
            opened_on: 0,
            email: "you".into(),
            busy: false,
            dialog: false,
            row: 0,
            scene: 1,
            moved: false,
            cloud: None,
            cloud_part: String::new(),
            scroll: None,
            jump: None,
            size: None,
            outline: Outline::default(),
            kit: Kit::default(),
        }
    }
}

#[derive(Clone, Default)]
struct Outline {
    origin: f32,
    view: f32,
    end: bool,
    blocks: Vec<(String, f32)>,
}

fn outline_id() -> egui::Id {
    egui::Id::new("gallery-outline")
}

fn block(ui: &mut egui::Ui, title: &str, call: &str, body: impl FnOnce(&mut egui::Ui)) {
    let p = pal();
    let top = ui.cursor().top();
    ui.ctx().data_mut(|d| {
        let o = d.get_temp_mut_or_default::<Outline>(outline_id());
        let y = top - o.origin;
        o.blocks.push((title.to_string(), y));
    });
    ui.horizontal(|ui| {
        ui::hud(ui, title, Some(p.text_2));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(egui::RichText::new(call).font(theme::font_mono(theme::T_MICRO + 1.0)).color(p.text_3));
        });
    });
    ui.add_space(8.0);
    ui.scope(body);
    ui.add_space(14.0);
    ui::separator(ui);
    ui.add_space(10.0);
}

const CASTS: [(&str, ncf::settings::Appearance); 3] = [("System", ncf::settings::Appearance::System), ("Light", ncf::settings::Appearance::Light), ("Dark", ncf::settings::Appearance::Dark)];
const GROUPS: [(&str, std::ops::Range<usize>); 3] = [("Concept", 0..1), ("Basics", 1..5), ("More", 5..10)];

fn shot_command(section: &str) -> String {
    let cast = if pal().dark { "dark" } else { "light" };
    format!("cargo run -p ncf-gallery -- --{cast} --no-splash --section {}", section.to_lowercase())
}

impl Gallery {
    fn page(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        match self.section {
            0 => self.mesh_page(ui, shell),
            1 => self.type_page(ui),
            2 => self.controls_page(ui, shell),
            3 => self.surfaces_page(ui),
            4 => self.colour_page(ui),
            5 => self.icons_page(ui),
            6 => self.marks_page(ui),
            7 => self.notices_page(ui, shell),
            8 => self.motion_page(ui),
            _ => self.cloud_page(ui, shell),
        }
    }

    fn go(&mut self, section: usize) {
        if section != self.section {
            self.section = section;
            self.scroll = None;
            self.jump = Some(0.0);
        }
    }
}

impl NcfApp for Gallery {
    fn parts(&self, _shell: &Shell) -> app::Parts {
        app::Parts::ALL
    }

    fn crumb(&self) -> Option<String> {
        Some(SECTIONS[self.section].0.to_string())
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        if ui::side_primary(ui, "Visit NativeCompute", Icon::Link).clicked() {
            shell.open_url(ncf::NATIVECOMPUTE_URL);
        }
        for (group, range) in GROUPS {
            ui::side_section(ui, group);
            for k in range {
                let (name, icon) = SECTIONS[k];
                if ui::side_link(ui, icon, name, None, self.section == k).clicked() {
                    self.go(k);
                }
            }
        }
    }

    fn toolbar(&mut self, left: &mut egui::Ui, right: &mut egui::Ui, shell: &mut Shell) {
        let tabs: Vec<ui::SegTab> = CASTS.iter().map(|(n, _)| ui::SegTab::new(n)).collect();
        let now = CASTS.iter().position(|(_, a)| *a == shell.look.appearance).unwrap_or(0);
        if let Some(k) = ui::seg_tabs_sized(left, &tabs, now, None, ui::Size::Sm) {
            shell.set_appearance(CASTS[k].1);
        }
        if ui::Btn::primary("Open palette").size(ui::Size::Sm).show(right).clicked() {
            shell.open_palette();
        }
        if ui::Btn::ghost("Copy shot command").icon(Icon::Copy).size(ui::Size::Sm).show(right).clicked() {
            right.ctx().copy_text(shot_command(SECTIONS[self.section].0));
            shell.ok("Copied", "The shot command for this page is on your clipboard.");
        }
    }

    fn inspector(&mut self, ui: &mut egui::Ui, _shell: &mut Shell) {
        let o = self.outline.clone();
        ui::side_section(ui, "On this page");
        if o.blocks.is_empty() {
            ui::caption(ui, "This page has no blocks.");
            return;
        }
        let here = if o.end && o.view > 0.0 { o.blocks.len() - 1 } else { o.blocks.iter().rposition(|(_, y)| *y <= o.view + 1.0).unwrap_or(0) };
        egui::ScrollArea::vertical().id_salt("gallery-outline").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (k, (title, y)) in o.blocks.iter().enumerate() {
                if ui::side_link(ui, Icon::ChevronRight, title, None, k == here).clicked() {
                    self.jump = Some(*y);
                }
            }
        });
    }

    fn status_bar(&mut self, left: &mut egui::Ui, right: &mut egui::Ui, _shell: &mut Shell) {
        let o = &self.outline;
        ui::stat(left, &SECTIONS.len().to_string(), "sections");
        ui::stat(left, &o.blocks.len().to_string(), if o.blocks.len() == 1 { "block on this page" } else { "blocks on this page" });
        ui::stat(left, &Icon::ALL.len().to_string(), "icons");
        ui::status_text(right, &format!("NCF {}", ncf::VERSION));
    }

    fn palette_items(&mut self, _shell: &Shell) -> Vec<ui::PaletteItem> {
        let mut v: Vec<ui::PaletteItem> = SECTIONS.iter().enumerate().map(|(k, (name, _))| ui::PaletteItem::new("Section", name, &format!("section:{k}"))).collect();
        v.extend(self.outline.blocks.iter().map(|(t, y)| ui::PaletteItem::new("Block", t, &format!("block:{y}"))));
        v
    }

    fn run(&mut self, action: &str, shell: &mut Shell) {
        if let Some(k) = action.strip_prefix("section:").and_then(|n| n.parse::<usize>().ok()) {
            self.go(k.min(SECTIONS.len() - 1));
        } else if let Some(y) = action.strip_prefix("block:").and_then(|n| n.parse::<f32>().ok()) {
            self.jump = Some(y);
        } else {
            self.answer(action, None, shell);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        if let Some(size) = self.size.take() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        }
        let pane = ui.max_rect().shrink2(Vec2::new(tokens::LAYOUT_HOME_PAD, 0.0));
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(pane).layout(Layout::top_down(Align::Min)));
        c.add_space(tokens::LAYOUT_HOME_PAD * 0.75);
        let (name, _) = SECTIONS[self.section];
        ui::giant_fit(&mut c, name, 44.0, 28.0, pane.width());
        c.add_space(14.0);
        let mut area = egui::ScrollArea::vertical().id_salt(("gallery", self.section)).auto_shrink([false, false]);
        if let Some(y) = self.jump.take().or(self.scroll) {
            area = area.vertical_scroll_offset(y);
        }
        let ctx = c.ctx().clone();
        let out = area.show(&mut c, |ui| {
            ui.set_max_width(ui.available_width() - 18.0);
            let origin = ui.cursor().top();
            ctx.data_mut(|d| d.insert_temp(outline_id(), Outline { origin, view: 0.0, end: false, blocks: Vec::new() }));
            self.page(ui, shell);
            ui.add_space(tokens::LAYOUT_HOME_PAD);
        });
        let mut o = ctx.data(|d| d.get_temp::<Outline>(outline_id())).unwrap_or_default();
        o.view = out.state.offset.y;
        o.end = out.state.offset.y + out.inner_rect.height() >= out.content_size.y - 1.0;
        self.outline = o;
    }

    fn answer(&mut self, action: &str, _text: Option<String>, shell: &mut Shell) {
        if let Some(d) = self.cloud.as_mut() {
            if d.signed_in.answer(action) {
                return;
            }
        }
        if action == "delete" {
            shell.ok("Deleted", "The item went to the bin. Nothing else changed.");
        }
    }
}

impl Gallery {
    fn kit_menu(&mut self, ui: &mut egui::Ui, shell: &Shell, id: &'static str, anchor: &egui::Response, items: &[(&str, Option<egui::KeyboardShortcut>)], current: usize) -> Option<usize> {
        if anchor.clicked() {
            self.kit.open = if self.kit.open == Some(id) { None } else { Some(id) };
            self.kit.opened_on = shell.frame_no;
        }
        if self.kit.open != Some(id) {
            return None;
        }
        let mut picked = None;
        let mut rects = vec![anchor.rect];
        let labels: Vec<&str> = items.iter().map(|(l, _)| *l).collect();
        let width = ui::menu_width(ui, &labels).max(anchor.rect.width());
        egui::Area::new(egui::Id::new(("gallery-kit-menu", id))).order(egui::Order::Foreground).fixed_pos(anchor.rect.left_bottom() + Vec2::new(0.0, ui::MENU_OFFSET)).show(ui.ctx(), |ui| {
            ui::popover_frame().show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = ui::MENU_GAP;
                for (k, (label, chord)) in items.iter().enumerate() {
                    if ui::MenuItem::new(label).chord(chord.as_ref()).selected(k == current).show(ui, &mut rects) {
                        picked = Some(k);
                    }
                }
            });
        });
        if picked.is_some() || (ui::Dismisser { opened_on: self.kit.opened_on }).should_close(ui.ctx(), shell.frame_no, &rects) {
            self.kit.open = None;
        }
        picked
    }

    fn mesh_page(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        let p = pal();
        let k = ncf::keys::shortcut(egui::Modifiers::COMMAND, egui::Key::K);
        block(ui, "Buttons", "ui::Btn::primary(label) · .size(Size::Lg) · .busy(true) · ui::icon_button_chord", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui::Btn::primary("Export").show(ui);
                ui::Btn::new("Import").show(ui);
                ui::Btn::ghost("Cancel").show(ui);
                ui::Btn::danger("Delete item").show(ui);
                ui::Btn::primary("Disabled").enabled(false).show(ui);
                ui::icon_button_chord(ui, Icon::Search, "Search", &k, ui::ICON_BUTTON);
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui::Btn::primary("Small").size(ui::Size::Sm).show(ui);
                ui::Btn::primary("Medium").show(ui);
                ui::Btn::primary("Large").size(ui::Size::Lg).show(ui);
                ui::Btn::new("Saving\u{2026}").busy(true).show(ui);
            });
        });
        block(ui, "Switching views", "ui::seg_tabs(ui, &tabs, current, None)", |ui| {
            if let Some(v) = ui::seg_tabs(ui, &[ui::SegTab::new("List"), ui::SegTab::new("Cards"), ui::SegTab::new("Read")], self.kit.view, None) {
                self.kit.view = v;
            }
        });
        block(ui, "Dropdown and select", "ui::select_button · ui::MenuItem · ui::select", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                let sort = ui::select_button(ui, "Sort", SORTS[self.kit.sort].0);
                let items: Vec<(&str, Option<egui::KeyboardShortcut>)> = SORTS.iter().map(|(l, key)| (*l, Some(ncf::keys::shortcut(egui::Modifiers::COMMAND, *key)))).collect();
                if let Some(v) = self.kit_menu(ui, shell, "sort", &sort, &items, self.kit.sort) {
                    self.kit.sort = v;
                }
                ui::caption(ui, "Page size");
                let size = ui::select(ui, PAGE_SIZES[self.kit.size], 180.0);
                let items: Vec<(&str, Option<egui::KeyboardShortcut>)> = PAGE_SIZES.iter().map(|l| (*l, None)).collect();
                if let Some(v) = self.kit_menu(ui, shell, "size", &size, &items, self.kit.size) {
                    self.kit.size = v;
                }
            });
        });
        block(ui, "Fields", "ui::Field::new(&mut text).label(..).icon(..).chord(..).error(..)", |ui| {
            let find = ncf::keys::shortcut(egui::Modifiers::COMMAND, egui::Key::F);
            let mut title = std::mem::take(&mut self.kit.title);
            let mut search = std::mem::take(&mut self.kit.search);
            let mut email = std::mem::take(&mut self.kit.email);
            let bad = !email.is_empty() && !email.split_once('@').is_some_and(|(a, b)| !a.is_empty() && !b.is_empty());
            ui::field_grid(ui, 3, |ui, i| match i {
                0 => {
                    ui::Field::new(&mut title).label("Title").hint("Untitled").show(ui);
                }
                1 => {
                    ui::Field::new(&mut search).label("Search every line").hint("Find a word").icon(Icon::Search).chord(Some(&find)).show(ui);
                }
                _ => {
                    ui::Field::new(&mut email).label("Email").hint("you@studio.com").error(bad.then_some("Add the part after @, like you@studio.com")).show(ui);
                }
            });
            self.kit.title = title;
            self.kit.search = search;
            self.kit.email = email;
        });
        block(ui, "Toggles and choices", "ui::toggle · ui::chip · ui::tag", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui::toggle(ui, &mut self.kit.sync);
                ui::body(ui, "Sync my settings");
                ui.add_space(14.0);
                ui::toggle(ui, &mut self.kit.sounds);
                ui::body(ui, "Sounds");
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui::chip(ui, "Draft 2", ui::Chip::Neutral);
                ui::chip(ui, "Blue pages", ui::Chip::Info);
                ui::tag(ui, "Night", Some(0));
                ui::tag(ui, "Day", Some(1));
                ui::tag(ui, "Dawn", Some(2));
            });
        });
        block(ui, "Feedback", "shell.ok · shell.ask · shell.open_palette · shell.open_settings · ui::update_box", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if ui::Btn::new("Show a toast").show(ui).clicked() {
                    shell.ok("Exported", "The file is in your Downloads folder.");
                }
                if ui::Btn::new("Confirm dialog").show(ui).clicked() {
                    shell.ask("Delete this item?", "It goes to the bin. You can bring it back from there.", "Delete", true, "delete");
                }
                if ui::Btn::new("Command palette").show(ui).clicked() {
                    shell.open_palette();
                }
                if ui::Btn::new("Settings dialog").show(ui).clicked() {
                    shell.open_settings("Appearance");
                }
            });
            ui.add_space(12.0);
            ui.allocate_ui(Vec2::new(ui.available_width().min(520.0), 90.0), |ui| {
                ui::update_box(ui, "Updating NCF Gallery", "0.5.2 \u{b7} 70%", Some(0.7));
            });
        });
        block(ui, "Empty state", "ui::empty_state(ui, icon, title, body, action)", |ui| {
            if ui::empty_state(ui, Icon::File, "Nothing in this space yet", "Move an item here from your library, or start a new one.", Some("New item")) {
                shell.say("New item", "This button makes a new item in a real app.");
            }
        });
        block(ui, "Palette and type", "pal().void, pal().panel, … · theme::type_galley(ctx, text, TYPE_*, colour)", |ui| {
            let (night, _) = p.tag(Some(0));
            let (day, _) = p.tag(Some(1));
            let (dawn, _) = p.tag(Some(2));
            let swatches = [
                ("Background", "void", p.void),
                ("Surface", "panel", p.panel),
                ("Raised", "panel_2", p.panel_2),
                ("Text", "text", p.text),
                ("Secondary text", "text_2", p.text_2),
                ("Accent", "signal", p.signal),
                ("Accent wash", "signal_soft", p.signal_soft),
                ("Success", "ok", p.ok),
                ("Danger", "danger", p.danger),
                ("Night", "tag 0", night),
                ("Day", "tag 1", day),
                ("Dawn", "tag 2", dawn),
            ];
            let cols = ((ui.available_width() + 10.0) / 170.0).floor().max(1.0) as usize;
            egui::Grid::new("gallery-kit-swatches").spacing(Vec2::new(10.0, 10.0)).show(ui, |ui| {
                for (i, (name, token, col)) in swatches.iter().enumerate() {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(160.0, 40.0), Sense::hover());
                    let chip = Rect::from_min_size(rect.min, Vec2::splat(40.0));
                    ui.painter().rect_filled(chip, egui::Rounding::same(theme::R_XS), *col);
                    ui.painter().rect_stroke(chip.shrink(0.5), egui::Rounding::same(theme::R_XS), Stroke::new(tokens::LINE, p.line));
                    ui.painter().text(Pos2::new(chip.right() + 10.0, rect.center().y - 1.0), egui::Align2::LEFT_BOTTOM, *name, theme::font_type(tokens::TYPE_LABEL), p.text);
                    ui.painter().text(Pos2::new(chip.right() + 10.0, rect.center().y + 1.0), egui::Align2::LEFT_TOP, *token, theme::font_mono(theme::T_MICRO), p.text_3);
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
            ui.add_space(16.0);
            let ctx = ui.ctx().clone();
            for (text, style) in [("Display", tokens::TYPE_TITLE), ("Section heading", tokens::TYPE_SECTION), ("Body text explains things in plain words, at a comfortable size.", tokens::TYPE_BODY)] {
                let g = theme::type_galley(&ctx, text, style, p.text);
                let (rect, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                ui.painter().galley(rect.min, g, p.text);
                ui.add_space(6.0);
            }
            ui.label(egui::RichText::new("cargo run -p ncf-gallery").font(theme::font_mono(theme::T_BODY)).color(p.text_2));
        });
    }
}

// pages here---

impl Gallery {
    fn type_page(&mut self, ui: &mut egui::Ui) {
        block(ui, "Display", "ui::giant(ui, text, size)", |ui| {
            ui::giant(ui, "NATIVECOMPUTE", 54.0);
        });
        block(ui, "Eyebrow", "ui::eyebrow(ui, text)", |ui| {
            ui::eyebrow(ui, "Continue writing");
        });
        block(ui, "Heading", "ui::heading(ui, text)", |ui| {
            ui::heading(ui, "Recent work");
        });
        block(ui, "Body", "ui::body(ui, text)", |ui| {
            ui::body(ui, "Body copy is short and plain. It says what happened and what to do next, then stops.");
        });
        block(ui, "Caption", "ui::caption(ui, text)", |ui| {
            ui::caption(ui, "Saved 2 minutes ago · 14 KB");
        });
        block(ui, "Label", "ui::hud(ui, text, None)", |ui| {
            ui.horizontal(|ui| {
                ui::hud(ui, &format!("Up to date · {}", ncf::VERSION), None);
                ui.add_space(16.0);
                ui::hud(ui, "Synced · 2s ago", Some(pal().signal_hi));
                ui.add_space(16.0);
                ui::hud(ui, "1,240 · 0,987 · 2,016", None);
            });
        });
        block(ui, "Scale", "theme::T_TITLE … T_MICRO", |ui| {
            let p = pal();
            for (label, size) in [("Title 26", theme::T_TITLE), ("Heading 17", theme::T_H), ("Body 14.5", theme::T_BODY), ("Small 13", theme::T_SM), ("Label 12", theme::T_LABEL), ("Caption 11", theme::T_CAP), ("Micro 10", theme::T_MICRO)] {
                ui.label(egui::RichText::new(label).font(theme::font_semi(size)).color(p.text));
            }
        });
        block(ui, "Fit to width", "ui::elide_to_width(ctx, text, font, tracking, width)", |ui| {
            let long = "A very long project title that would never fit in a card this narrow";
            let fitted = ui::elide_to_width(ui.ctx(), long, theme::font_semi(theme::T_BODY), 0.0, 260.0);
            ui.label(egui::RichText::new(fitted).font(theme::font_semi(theme::T_BODY)).color(pal().text));
        });
    }

    fn controls_page(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        block(ui, "Buttons", "ui::Btn::new(label).kind(Kind::Primary).size(Size::Md).show(ui)", |ui| {
            for size in [ui::Size::Sm, ui::Size::Md, ui::Size::Lg] {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui::Btn::primary("New script").icon(Icon::Plus).size(size).show(ui);
                    ui::Btn::new("Export").icon(Icon::Download).size(size).show(ui);
                    ui::Btn::ghost("Skip").size(size).show(ui);
                    ui::Btn::danger("Delete script").size(size).show(ui);
                });
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if ui::Btn::primary(if self.busy { "Saving…" } else { "Save" }).busy(self.busy).show(ui).clicked() {
                    self.busy = true;
                }
                if self.busy && ui::Btn::ghost("Stop").size(ui::Size::Sm).show(ui).clicked() {
                    self.busy = false;
                }
                ui::Btn::new("Not yet").enabled(false).show(ui);
            });
        });
        block(ui, "Icon buttons", "ui::icon_button_chord(ui, icon, name, &chord, ui::ICON_BUTTON)", |ui| {
            let find = ncf::keys::shortcut(egui::Modifiers::COMMAND, egui::Key::F);
            let more = ncf::keys::shortcut(egui::Modifiers::COMMAND, egui::Key::Period);
            ui.horizontal(|ui| {
                ui::icon_button_chord(ui, Icon::Search, "Search", &find, ui::ICON_BUTTON);
                ui::icon_button(ui, Icon::Settings, "Settings", ui::ICON_BUTTON);
                ui::icon_button(ui, Icon::Trash, "Delete", ui::ICON_BUTTON);
                ui::icon_button_chord(ui, Icon::More, "More", &more, ui::ICON_BUTTON);
                ui.add_space(10.0);
                for (icon, name) in [(Icon::Eye, "Preview"), (Icon::Pencil, "Edit"), (Icon::Note, "Comments")] {
                    ui::icon_button(ui, icon, name, ui::ICON_BUTTON_SM);
                }
            });
        });
        block(ui, "Tooltips and keycaps", "ui::tip(resp, name, Some(&chord)) · keys::cap(ui, &chord)", |ui| {
            let palette = ncf::keys::shortcut(egui::Modifiers::COMMAND, egui::Key::K);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ncf::keys::cap(ui, &palette);
                ncf::keys::cap(ui, &ncf::keys::shortcut(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::E));
                ncf::keys::cap_text(ui, "Esc");
                ui.add_space(16.0);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(260.0, 80.0), Sense::hover());
                let target = Rect::from_min_size(rect.min + Vec2::new(90.0, 4.0), Vec2::splat(ui::ICON_BUTTON_SM));
                theme::hover_surface(ui.painter(), target, theme::R_SM, pal().signal, 1.0, false);
                ncf::icons::draw(ui.painter(), Rect::from_center_size(target.center(), Vec2::splat(16.0)), Icon::More, pal().text);
                let galley = ui.painter().layout_no_wrap(ui::tip_text("More", Some(&palette)), theme::font_med(theme::T_CAP), pal().tooltip_text);
                let tip = ui::tip_rect(rect, target, galley.rect.size() + ui::TIP_PAD * 2.0);
                ui.painter().rect_filled(tip, egui::Rounding::same(theme::R_XS), pal().tooltip);
                ui.painter().galley(tip.min + ui::TIP_PAD, galley, pal().tooltip_text);
            });
        });
        block(ui, "Ribbon", "ui::ribbon_button(ui, icon, label, tip, on)", |ui| {
            ui.horizontal(|ui| {
                ui::ribbon_button(ui, Icon::Bold, "Bold", &format!("Bold · {}+B", ncf::OS.command_key()), true);
                ui::ribbon_button(ui, Icon::Italic, "Italic", &format!("Italic · {}+I", ncf::OS.command_key()), false);
                ui::ribbon_button(ui, Icon::List, "List", "List", false);
            });
        });
        block(ui, "Chips, tags and links", "ui::chip(ui, text, Chip::Info) · ui::tag(ui, text, tone) · ui::link", |ui| {
            ui.horizontal(|ui| {
                ui::chip(ui, "Draft 3", ui::Chip::Neutral);
                ui::chip(ui, "Blue revision", ui::Chip::Info);
                ui::chip_button(ui, "+ Draft");
                ui.add_space(12.0);
                ui::tag(ui, "Night", Some(0));
                ui::tag(ui, "Day", Some(1));
                ui::tag(ui, "Dawn", Some(2));
                ui::tag(ui, "Unsorted", None);
                ui.add_space(12.0);
                if ui::link(ui, "nativecompute.net") {
                    shell.open_url(ncf::NATIVECOMPUTE_URL);
                }
            });
        });
        block(ui, "Fields", "ui::Field::new(&mut text).label(..).error(..).show(ui) · ui::search_field", |ui| {
            let find = ncf::keys::shortcut(egui::Modifiers::COMMAND, egui::Key::F);
            let mut name = std::mem::take(&mut self.name);
            let mut email = std::mem::take(&mut self.email);
            let mut note = std::mem::take(&mut self.note);
            let bad = !email.is_empty() && !email.contains('@');
            ui::field_grid(ui, 3, |ui, i| match i {
                0 => {
                    ui::Field::new(&mut name).label("Title").hint("Untitled script").show(ui);
                }
                1 => {
                    ui::Field::new(&mut email)
                        .label("Email")
                        .hint("you@studio.com")
                        .error(bad.then_some("Add the part after @, like you@studio.com"))
                        .show(ui);
                }
                _ => {
                    ui::Field::new(&mut note).label("Search").hint("Find in this script").icon(Icon::Search).chord(Some(&find)).show(ui);
                }
            });
            self.name = name;
            self.email = email;
            self.note = note;
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui::select(ui, &self.menu_pick, 220.0);
                ui::select_button(ui, "Sort", &self.menu_pick);
                ui.add_space(12.0);
                ui::stat(ui, "112", "pages");
                ui::stat(ui, "48", "scenes");
            });
        });
        block(ui, "Switches", "ui::toggle · ui::toggle_row", |ui| {
            ui.set_max_width(520.0);
            ui::toggle_row(ui, "Check for updates", "Once a day, from GitHub releases.", &mut self.on);
            ui::toggle_row(ui, "Compact cards", "One line per item.", &mut self.off);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui::toggle(ui, &mut self.on);
                ui::toggle(ui, &mut self.off);
            });
        });
        block(ui, "Slider", "ui::slider(ui, &mut value, 0.0..=1.0)", |ui| {
            ui.set_max_width(420.0);
            ui::slider(ui, &mut self.level, 0.0..=1.0);
        });
        block(ui, "Segmented control", "ui::seg_tabs(ui, &tabs, current, width) · ui::seg_tabs_sized(.., Size::Sm)", |ui| {
            let tabs = [ui::SegTab::new("Write"), ui::SegTab::new("Cards"), ui::SegTab { label: "Notes", icon: None, count: Some(3) }, ui::SegTab::new("Read")];
            if let Some(k) = ui::seg_tabs(ui, &tabs, self.seg.min(3), None) {
                self.seg = k;
            }
            ui.add_space(10.0);
            if let Some(k) = ui::seg_tabs(ui, &[ui::SegTab::new("Scenes"), ui::SegTab::new("Cast"), ui::SegTab::new("Notes")], self.tab.min(2), Some(360.0)) {
                self.tab = k;
            }
            ui.add_space(10.0);
            if let Some(k) = ui::seg_tabs_sized(ui, &[ui::SegTab::new("Dark"), ui::SegTab::new("Light"), ui::SegTab::new("System")], self.tab.min(2), None, ui::Size::Sm) {
                self.tab = k;
            }
        });
        block(ui, "Dropdown and menu", "ui::dropdown · ui::popover_frame · ui::MenuItem · ui::menu_separator", |ui| {
            let resp = ui::select_button(ui, "Sort", &self.menu_pick);
            if resp.clicked() {
                self.menu_open = !self.menu_open;
                self.opened_on = shell.frame_no;
            }
            if self.menu_open {
                let mut rects = vec![resp.rect];
                let width = ui::menu_width(ui, &["Newest first", "A to Z", "Starred", "Clear all"]);
                let copy = ncf::keys::shortcut(egui::Modifiers::COMMAND, egui::Key::C);
                egui::Area::new(egui::Id::new("gallery-menu")).order(egui::Order::Foreground).fixed_pos(resp.rect.left_bottom() + Vec2::new(0.0, ui::MENU_OFFSET)).show(ui.ctx(), |ui| {
                    ui::popover_frame().show(ui, |ui| {
                        ui.set_width(width);
                        ui.spacing_mut().item_spacing.y = ui::MENU_GAP;
                        for (label, icon) in [("Newest first", Icon::History), ("A to Z", Icon::List), ("Starred", Icon::Star)] {
                            if ui::MenuItem::new(label).icon(icon).selected(self.menu_pick == label).show(ui, &mut rects) {
                                self.menu_pick = label.into();
                                self.menu_open = false;
                            }
                        }
                        ui::MenuItem::new("Copy link").icon(Icon::Link).chord(Some(&copy)).show(ui, &mut rects);
                        ui::menu_separator(ui);
                        if ui::MenuItem::new("Clear all").icon(Icon::Trash).danger(true).show(ui, &mut rects) {
                            self.menu_open = false;
                        }
                    });
                });
                if (ui::Dismisser { opened_on: self.opened_on }).should_close(ui.ctx(), shell.frame_no, &rects) {
                    self.menu_open = false;
                }
            }
        });
    }

    fn surfaces_page(&mut self, ui: &mut egui::Ui) {
        let p = pal();
        block(ui, "Panel", "theme::panel_box() · theme::panel(painter, rect)", |ui| {
            theme::panel_box().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui::section(ui, "Where things live");
                ui::caption(ui, "~/.local/share/Ledger");
                ui.add_space(6.0);
                ui::button(ui, "Open the folder", Some(Icon::Folder), false);
            });
        });
        block(ui, "Rows", "ui::Row::new(title).caption(..).lead(Lead::Cover(id)).trailing(..).selected(on).show(ui)", |ui| {
            ui.set_max_width(560.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            let rows = [("Crossfire", "Feature · draft 3"), ("The Long Night", "Pilot · draft 1"), ("Harbour Lights", "Short · first pass")];
            for (i, (title, caption)) in rows.iter().enumerate() {
                if ui::Row::new(title).caption(caption).lead(ui::Lead::Cover(title)).trailing(ui::Trailing::Chip(if i == 0 { "Blue revision" } else { "Draft" }, if i == 0 { ui::Chip::Info } else { ui::Chip::Neutral })).selected(self.row == i).show(ui).clicked() {
                    self.row = i;
                }
            }
            ui.add_space(6.0);
            for (i, title) in ["Opening on the pier", "The call", "Night shift"].iter().enumerate() {
                if ui::Row::new(title).caption("Scene").lead(ui::Lead::Number(i + 1)).trailing(ui::Trailing::Tag(["Night", "Day", "Dawn"][i], Some(i))).selected(self.scene == i).show(ui).clicked() {
                    self.scene = i;
                }
            }
            ui.add_space(6.0);
            ui::Row::new("You").caption("Owner").lead(ui::Lead::Avatar("Y", 0)).trailing(ui::Trailing::Text("Can edit")).show(ui);
        });
        block(ui, "Tiles", "ui::tile(ui, clickable, |ui| ..) · ui::tile_header · ui::link_arrow", |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = tokens::LAYOUT_GRID_GAP;
                ui.allocate_ui(Vec2::new(300.0, 220.0), |ui| {
                    ui::tile(ui, true, |ui| {
                        ui.set_width(256.0);
                        ui::eyebrow(ui, "Continue");
                        ui.add(egui::Label::new(egui::RichText::new("Crossfire").font(theme::font_type(tokens::TYPE_TILE_TITLE)).color(pal().text)));
                        ui::body(ui, "Scene 12, the call.");
                        let (r, _) = ui.allocate_exact_size(Vec2::new(256.0, 6.0), Sense::hover());
                        theme::gradient_bar(ui.painter(), r, 0.4);
                        ui::link_arrow(ui, "Open where you left off");
                    });
                });
                ui.allocate_ui(Vec2::new(300.0, 220.0), |ui| {
                    ui::tile(ui, false, |ui| {
                        ui.set_width(256.0);
                        ui::tile_header(ui, "Recent", Some("See all"));
                        ui::caption(ui, "Scripts you opened lately show here.");
                    });
                });
            });
        });
        block(ui, "Board", "ui::lane(ui, name, group, count, |ui| ..) · ui::Card", |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                for (g, (name, cards)) in [("Act one", ["Opening on the pier", "The call"]), ("Act two", ["Night shift", "Harbour"])].iter().enumerate() {
                    ui.allocate_ui(Vec2::new(240.0, 300.0), |ui| {
                        ui.set_width(240.0);
                        ui::lane(ui, name, g, Some(cards.len()), |ui| {
                            for (i, title) in cards.iter().enumerate() {
                                let n = format!("{:02}", g * 2 + i + 1);
                                let card = ui::Card { number: Some(&n), title, line: "A short line about the scene.", tag: (i == 0).then_some(("Night", Some(0))), dragging: g == 1 && i == 1 };
                                card.show(ui);
                            }
                        });
                    });
                }
            });
        });
        block(ui, "Notes", "ui::Note { initials, avatar, name, text, when }.show(ui)", |ui| {
            ui.set_max_width(420.0);
            ui::Note { initials: "Y", avatar: 0, name: "You", text: "Move this scene before the call, so the reveal lands.", when: "Scene 12" }.show(ui);
        });
        block(ui, "Update box", "ui::update_box(ui, title, detail, Some(fraction))", |ui| {
            ui.set_max_width(420.0);
            ui::update_box(ui, "Downloading the update", "0.5.2 · 64%", Some(0.64));
        });
        block(ui, "Bars", "ui::pill_bar(ui, |ui| ..) · theme::glass", |ui| {
            ui::pill_bar(ui, |ui| {
                ui::seg_tabs_sized(ui, &[ui::SegTab::new("Write"), ui::SegTab::new("Cards"), ui::SegTab::new("Read")], 0, None, ui::Size::Sm);
                ui::rule(ui, 18.0);
                ui::ribbon_button(ui, Icon::Bold, "", "Bold", false);
                ui::ribbon_button(ui, Icon::Italic, "", "Italic", false);
                ui::ribbon_button(ui, Icon::Star, "Starred", "", true);
            });
        });
        block(ui, "Sidebar links", "ui::side_link · ui::side_section · ui::search_trigger", |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(620.0), 230.0), Sense::hover());
            let side = Rect::from_min_size(rect.min, Vec2::new(tokens::LAYOUT_SIDE_W, rect.height()));
            ui.painter().rect_filled(side, egui::Rounding::same(theme::R_MD), p.side_bg);
            ui.painter().rect_stroke(side.shrink(0.5), egui::Rounding::same(theme::R_MD), Stroke::new(tokens::LINE, p.line));
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(side.shrink2(Vec2::new(tokens::LAYOUT_SIDE_PAD_X, tokens::LAYOUT_SIDE_PAD_Y))).layout(Layout::top_down(Align::Min)));
            c.spacing_mut().item_spacing.y = 2.0;
            ui::side_link(&mut c, Icon::Home, "Home", None, false);
            ui::side_link(&mut c, Icon::File, "Crossfire", Some("open"), true);
            ui::side_link(&mut c, Icon::Star, "Starred", Some("3"), false);
            ui::side_section(&mut c, "Cloud");
            ui::side_link(&mut c, Icon::Cloud, "My cloud", None, false);
            let mut t = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(side.right() + 20.0, side.top()), Pos2::new(rect.right(), side.top() + 40.0))).layout(Layout::left_to_right(Align::Center)));
            let w = t.available_width().min(tokens::LAYOUT_SEARCH_W);
            let k = ncf::keys::label(&ncf::keys::shortcut(egui::Modifiers::COMMAND, egui::Key::K));
            ui::search_trigger(&mut t, w, "Search or jump to…", &k);
        });
        block(ui, "Dialog", "ui::dialog(ctx, id, &Dialog { title, small }, body, footer)", |ui| {
            if ui::Btn::new("Open a dialog").show(ui).clicked() {
                self.dialog = true;
            }
            if self.dialog {
                let mut close = false;
                let mut title = std::mem::take(&mut self.name);
                let out = ui::dialog(
                    ui.ctx(),
                    "gallery-dialog",
                    &ui::Dialog { title: "Rename script", small: true },
                    |ui| {
                        ui::Field::new(&mut title).label("Title").hint("Untitled script").show(ui);
                    },
                    |ui| {
                        if ui::Btn::primary("Rename").show(ui).clicked() {
                            close = true;
                        }
                        if ui::Btn::ghost("Cancel").show(ui).clicked() {
                            close = true;
                        }
                    },
                );
                self.name = title;
                if close || out == ui::DialogOut::Close {
                    self.dialog = false;
                }
            }
        });
        block(ui, "Section and separator", "ui::section(ui, label) · ui::separator(ui)", |ui| {
            ui::section(ui, "Motion");
            ui::caption(ui, "A section label groups the rows under it.");
            ui::separator(ui);
        });
        block(ui, "Focus ring", "ui::focus(ui, &resp, rect, radius) · theme::focus_ring_r", |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(160.0, tokens::LAYOUT_CONTROL_H), Sense::hover());
            ui.painter().rect_filled(rect, egui::Rounding::same(theme::R_SM), p.deep);
            ui.painter().rect_stroke(rect.shrink(0.5), egui::Rounding::same(theme::R_SM), Stroke::new(tokens::LINE, p.line_strong));
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "Keyboard focus", theme::font_type(tokens::TYPE_BUTTON), p.text);
            theme::focus_ring_r(ui.painter(), rect, theme::R_SM);
        });
        block(ui, "Empty state", "ui::empty_state(ui, icon, title, body, action)", |ui| {
            ui::empty_state(ui, Icon::File, "Nothing here yet", "Make your first script and it shows up here.", Some("New script"));
        });
    }

    fn mesh_blocks(&mut self, ui: &mut egui::Ui) {
        let p = pal();
        block(ui, "Hero", "theme::mesh(painter, rect, 18.0, MeshKind::Hero)", |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 250.0), Sense::hover());
            theme::mesh(ui.painter(), rect, theme::R_LG, MeshKind::Hero);
            let white = |a: f32| theme::wash(egui::Color32::from_rgb(0xfa, 0xfa, 0xfa), (a * 255.0).round() as u8);
            let ctx = ui.ctx();
            let rows = [
                (theme::type_galley(ctx, "This week", tokens::TYPE_EYEBROW, white(0.75)), 10.0),
                (theme::type_galley(ctx, "Good evening", tokens::TYPE_HERO, white(1.0)), 12.0),
                (theme::type_galley(ctx, "Colour lives only in the mesh: heroes, covers, the mark and empty states.", tokens::TYPE_BODY, white(0.86)), 0.0),
            ];
            let total: f32 = rows.iter().map(|(g, gap)| g.size().y + gap).sum();
            let mut y = rect.center().y - total * 0.5;
            for (g, gap) in rows {
                let h = g.size().y;
                ui.painter().galley(Pos2::new(rect.left() + 34.0, y), g, p.text);
                y += h + gap;
            }
        });
        block(ui, "Covers and mark", "theme::mesh(…, MeshKind::Cover(i)) · theme::cover_for(id) · MeshKind::Mark", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                for (i, letter) in ["C", "L", "H"].iter().enumerate() {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(40.0, 52.0), Sense::hover());
                    theme::mesh(ui.painter(), rect, theme::R_XS, MeshKind::Cover(i));
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, *letter, theme::font_heading(18.0), egui::Color32::WHITE);
                }
                ui.add_space(12.0);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::hover());
                theme::mesh(ui.painter(), rect, 7.0, MeshKind::Mark);
            });
        });
        block(ui, "Progress and marker", "theme::gradient_bar(painter, rect, fraction) · theme::marker(painter, rect)", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                for f in [0.3, 0.6] {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(240.0, 8.0), Sense::hover());
                    theme::gradient_bar(ui.painter(), rect, f);
                }
                let (rect, _) = ui.allocate_exact_size(Vec2::new(24.0, 24.0), Sense::hover());
                theme::marker(ui.painter(), rect);
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "07", theme::font_bold(11.0), egui::Color32::WHITE);
            });
        });
        block(ui, "Empty state", "theme::mesh(painter, rect, 12.0, MeshKind::Empty)", |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(420.0), 170.0), Sense::hover());
            theme::mesh(ui.painter(), rect, theme::R_MD, MeshKind::Empty);
            ui.painter().rect_stroke(rect.shrink(0.5), egui::Rounding::same(theme::R_MD), Stroke::new(1.0_f32, p.line));
            let chip = Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 26.0 + 23.0), Vec2::splat(46.0));
            ui.painter().rect_filled(chip, egui::Rounding::same(14.0), p.signal_soft);
            ncf::icons::draw(ui.painter(), chip.shrink(13.0), Icon::Folder, p.signal_hi);
            ui.painter().text(Pos2::new(rect.center().x, chip.bottom() + 22.0), egui::Align2::CENTER_CENTER, "Nothing here yet", theme::font_heading(16.0), p.text);
            ui.painter().text(Pos2::new(rect.center().x, chip.bottom() + 46.0), egui::Align2::CENTER_CENTER, "New items show up here.", theme::font(13.0), p.text_2);
        });
    }

    fn colour_page(&mut self, ui: &mut egui::Ui) {
        self.mesh_blocks(ui);
        let p = pal();
        block(ui, "Tokens", "pal().void, pal().signal, …", |ui| {
            let named = p.colors.named();
            let cols = ((ui.available_width() + 10.0) / 190.0).floor().max(1.0) as usize;
            egui::Grid::new("gallery-colours").spacing(Vec2::new(10.0, 10.0)).show(ui, |ui| {
                for (i, (name, col)) in named.iter().enumerate() {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(180.0, 54.0), Sense::hover());
                    let chip = Rect::from_min_size(rect.min, Vec2::new(54.0, 54.0));
                    ui.painter().rect_filled(chip, egui::Rounding::same(theme::R_SM), *col);
                    ui.painter().rect_stroke(chip.shrink(0.5), egui::Rounding::same(theme::R_SM), Stroke::new(1.0_f32, p.line));
                    ui.painter().text(Pos2::new(chip.right() + 10.0, rect.top() + 18.0), egui::Align2::LEFT_CENTER, *name, theme::font_semi(theme::T_SM), p.text);
                    let [r, g, b, a] = col.to_srgba_unmultiplied();
                    let hex = if a == 255 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") };
                    theme::tracked_text(ui.painter(), Pos2::new(chip.right() + 10.0, rect.top() + 38.0), &hex.to_uppercase(), theme::font_hud(theme::T_MICRO), p.text_3, theme::HUD_TRACKING);
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
        });
        block(ui, "Groups", "pal().group(i)", |ui| {
            ui.horizontal(|ui| {
                for i in 0..6 {
                    ui::swatch(ui, p.group(i), &format!("group {i}"), i == 0, None);
                }
            });
        });
        block(ui, "Brights", "pal().bright(i) · pal().tile(i) with pal().on_tile", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for (i, name) in ["Coral", "Lilac", "Sun", "Sky", "Mint", "Rose"].iter().enumerate() {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(96.0, 64.0), Sense::hover());
                    ui.painter().rect_filled(rect, egui::Rounding::same(theme::R_MD), p.bright(i));
                    ui.painter().text(rect.left_bottom() + Vec2::new(12.0, -14.0), egui::Align2::LEFT_CENTER, *name, theme::font_bold(theme::T_SM), p.on_tile);
                }
            });
        });
    }

    fn icons_page(&mut self, ui: &mut egui::Ui) {
        let p = pal();
        block(ui, "Icon set", "icons::show(ui, Icon::Search, 16.0, color)", |ui| {
            let cols = ((ui.available_width()) / 120.0).floor().max(1.0) as usize;
            egui::Grid::new("gallery-icons").spacing(Vec2::new(0.0, 6.0)).show(ui, |ui| {
                for (i, icon) in Icon::ALL.iter().enumerate() {
                    ui.allocate_ui_with_layout(Vec2::new(120.0, 28.0), Layout::left_to_right(Align::Center), |ui| {
                        ui.set_width(120.0);
                        ncf::icons::show(ui, *icon, 16.0, p.text);
                        ui.label(egui::RichText::new(format!("{icon:?}")).font(theme::font(theme::T_CAP)).color(p.text_2));
                    });
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
        });
    }

    fn marks_page(&mut self, ui: &mut egui::Ui) {
        let p = pal();
        block(ui, "NativeCompute", "mark::NATIVECOMPUTE.paint_glyph(painter, rect)", |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 120.0), Sense::hover());
            mark::NATIVECOMPUTE.paint_glyph(ui.painter(), Rect::from_min_size(rect.min, Vec2::splat(120.0)));
            ui.painter().text(Pos2::new(rect.left() + 150.0, rect.center().y), egui::Align2::LEFT_CENTER, tokens::BRAND, theme::font_bold(30.0), p.text);
        });
        block(ui, "App icon", "AppMark::drawn(name, &[slab(..), line(..)]).paint(painter, rect)", |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 128.0), Sense::hover());
            let mut x = rect.left();
            for size in [128.0, 64.0, 32.0, 16.0] {
                let r = Rect::from_min_size(Pos2::new(x, rect.bottom() - size), Vec2::splat(size));
                MARK.paint(ui.painter(), r);
                x += size + 24.0;
            }
            let r = Rect::from_min_size(Pos2::new(x + 24.0, rect.bottom() - 128.0), Vec2::splat(128.0));
            mark::NATIVECOMPUTE.paint(ui.painter(), r);
        });
        block(ui, "Spinner", "mark::spinner(painter, centre, radius, anim::clock(ctx), color)", |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(60.0, 60.0), Sense::hover());
            mark::spinner(ui.painter(), rect.center(), 20.0, anim::clock(ui.ctx()), p.signal_hi);
            anim::keep_going(ui.ctx());
        });
    }

    fn notices_page(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        block(ui, "Notices", "shell.say · shell.ok · shell.warn · shell.offer", |ui| {
            ui.horizontal(|ui| {
                if ui::button(ui, "Say", Some(Icon::Info), false) {
                    shell.say("Ledger 0.2.0 is out", "Download it from Settings → About.");
                }
                if ui::button(ui, "Ok", Some(Icon::Check), false) {
                    shell.ok("Exported", "Saved to Documents as Ledger.pdf.");
                }
                if ui::button(ui, "Warn", Some(Icon::Warning), false) {
                    shell.warn("Could not save", "The folder is read-only. Pick another one in Settings.");
                }
                if ui::button(ui, "Offer", Some(Icon::Refresh), false) {
                    shell.offer("Moved to the bin", "", "Undo", "undo");
                }
            });
        });
        block(ui, "Confirm", "shell.ask(title, body, yes, danger, action)", |ui| {
            if ui::button(ui, "Delete item", Some(Icon::Trash), false) {
                shell.ask("Delete Launch notes?", "It goes to the bin. You can bring it back for 30 days.", "Delete", true, "delete");
            }
        });
        block(ui, "Settings window", "shell.open_settings(tab)", |ui| {
            if ui::button(ui, "Open Settings", Some(Icon::Settings), false) {
                shell.open_settings("Appearance");
            }
        });
    }

    fn cloud_page(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        use ncf::cloud::{fake, view, SyncState};
        let part = self.cloud_part.clone();
        let demo = self.cloud.get_or_insert_with(|| {
            let mut d = fake::demo(INFO);
            if part == "waiting" {
                d.signed_out.sign_in_with_browser(false);
                d.signed_out.take_urls();
            }
            d
        });
        demo.signed_in.poll();
        demo.signed_out.poll();
        for (title, body, tone) in demo.signed_in.take_notices().into_iter().chain(demo.signed_out.take_notices()) {
            shell.deck.say(&title, &body, tone);
        }
        for url in demo.signed_in.take_urls().into_iter().chain(demo.signed_out.take_urls()) {
            shell.deck.say("Opens in your browser", &url, ncf::alerts::Tone::Info);
        }
        for q in demo.signed_in.take_asks() {
            shell.ask(&q.title, &q.body, &q.yes, q.danger, &q.action);
        }
        let column = |ui: &mut egui::Ui, body: &mut dyn FnMut(&mut egui::Ui)| {
            let w = ui.available_width().min(460.0);
            ui.allocate_ui_with_layout(Vec2::new(w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(w);
                body(ui);
            });
        };
        let show = |name: &str| part.is_empty() || part == name || (name == "signin" && part == "waiting");
        if show("readout") {
            block(ui, "Sync readout", "cloud::view::readout(ui, &state, now)", |ui| {
                let now = ncf::cloud::unix_now();
                for s in [
                    SyncState { signed_in: true, online: true, last_sync: Some(now - 2), ..Default::default() },
                    SyncState { signed_in: true, online: true, waiting: 2, ..Default::default() },
                    SyncState { signed_in: true, online: false, waiting: 3, ..Default::default() },
                    SyncState::default(),
                ] {
                    view::readout(ui, &s, now);
                }
            });
        }
        if show("signin") {
            block(ui, "Sign in", "Account::account_ui · signed out", |ui| column(ui, &mut |ui| demo.signed_out.account_ui(ui)));
        }
        if show("account") {
            block(ui, "Account", "Account::account_ui · signed in", |ui| column(ui, &mut |ui| demo.signed_in.account_ui(ui)));
        }
        if show("orgs") {
            block(ui, "Organizations", "Account::orgs_ui", |ui| column(ui, &mut |ui| demo.signed_in.orgs_ui(ui)));
        }
    }

    fn motion_page(&mut self, ui: &mut egui::Ui) {
        let p = pal();
        block(ui, "Ease", "anim::ease(ctx, id, on, tokens::MOTION_BASE)", |ui| {
            if ui::button(ui, if self.moved { "Back" } else { "Move" }, Some(Icon::ArrowRight), false) {
                self.moved = !self.moved;
            }
            ui.add_space(8.0);
            let (track, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(520.0), 34.0), Sense::hover());
            ui.painter().rect_filled(Rect::from_min_size(Pos2::new(track.left(), track.center().y - 1.0), Vec2::new(track.width(), 2.0)), egui::Rounding::same(1.0), p.line_strong);
            for (row, secs) in [(0.0, tokens::MOTION_FAST), (1.0, tokens::MOTION_BASE), (2.0, tokens::MOTION_SLOW)] {
                let t = anim::ease(ui.ctx(), ("gallery-move", row as i32), self.moved, secs);
                let x = track.left() + (track.width() - 10.0) * t;
                let y = track.top() + 6.0 + row * 11.0;
                ui.painter().circle_filled(Pos2::new(x + 5.0, y + 3.0), 4.0, p.signal);
            }
        });
        block(ui, "Hover", "theme::mix(rest, hot, anim::ease(..)) over MOTION_QUICK", |ui| {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(220.0, 40.0), Sense::hover());
            let t = anim::ease(ui.ctx(), resp.id, resp.hovered(), tokens::MOTION_QUICK);
            let r = egui::Rounding::same(rect.height() * 0.5);
            ui.painter().rect_filled(rect, r, theme::mix(p.signal, p.signal_deep, t));
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "Hover me", theme::font_bold(theme::T_SM), p.ink);
        });
        block(ui, "Durations", "tokens::MOTION_*", |ui| {
            for (name, v) in [("fast", tokens::MOTION_FAST), ("quick", tokens::MOTION_QUICK), ("base", tokens::MOTION_BASE), ("slow", tokens::MOTION_SLOW), ("hover", tokens::MOTION_HOVER)] {
                ui::hud(ui, &format!("{name} / {} ms", (v * 1000.0).round()), None);
            }
        });
    }
}

fn write_mesh(dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for dark in [false, true] {
        let p = theme::palette(dark);
        let cast = if dark { "dark" } else { "light" };
        let mut shots = vec![("hero".to_string(), MeshKind::Hero, [1118, 250]), ("mark".to_string(), MeshKind::Mark, [22, 22]), ("empty".to_string(), MeshKind::Empty, [420, 170])];
        shots.extend((0..ncf::mesh::COVERS).map(|i| (format!("cover{}", i + 1), MeshKind::Cover(i), [40, 52])));
        for (name, kind, [w, h]) in shots {
            let image = theme::mesh_image(kind, [w * 2, h * 2], 2.0, &p);
            theme::write_png(&dir.join(format!("{name}-{cast}.png")), &image)?;
        }
    }
    Ok(())
}

fn main() -> ncf::eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(dir) = args.iter().position(|a| a == "--write-mesh").and_then(|i| args.get(i + 1)) {
        if let Err(e) = write_mesh(std::path::Path::new(dir)) {
            eprintln!("could not write the mesh images: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    let mut shell = Shell::new(INFO);
    if args.iter().any(|a| a == "--light") {
        shell.look.set_appearance(ncf::settings::Appearance::Light);
    }
    if args.iter().any(|a| a == "--dark") {
        shell.look.set_appearance(ncf::settings::Appearance::Dark);
    }
    if args.iter().any(|a| a == "--system") {
        shell.look.set_appearance(ncf::settings::Appearance::System);
    }
    if args.iter().any(|a| a == "--no-splash") {
        shell.look.splash = false;
    }
    shell.look.check_updates = false;
    let section = args
        .iter()
        .position(|a| a == "--section")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| SECTIONS.iter().position(|(n, _)| n.eq_ignore_ascii_case(s)))
        .unwrap_or(0);
    let cloud_part = args.iter().position(|a| a == "--cloud").and_then(|i| args.get(i + 1)).cloned().unwrap_or_default();
    let section = if cloud_part.is_empty() { section } else { SECTIONS.len() - 1 };
    let scroll = args.iter().position(|a| a == "--scroll").and_then(|i| args.get(i + 1)).and_then(|s| s.parse::<f32>().ok());
    let size = args.iter().position(|a| a == "--size").and_then(|i| args.get(i + 1)).and_then(|s| {
        let (w, h) = s.split_once('x')?;
        Some(Vec2::new(w.parse().ok()?, h.parse().ok()?))
    });
    let palette = args.iter().position(|a| a == "--palette").and_then(|i| args.get(i + 1)).cloned();
    app::run_with(shell, move |_ctx, shell| {
        let mut g = Gallery::new(section);
        g.scroll = scroll;
        g.size = size;
        if let Some(q) = palette {
            shell.open_palette_with(&q);
        }
        match cloud_part.as_str() {
            "settings" | "settings-orgs" => {
                shell.cloud = Some(ncf::cloud::fake::demo(INFO).signed_in);
                shell.open_settings(if cloud_part == "settings" { "Account" } else { "Organizations" });
            }
            _ => g.cloud_part = cloud_part,
        }
        g
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ncf::testing::Harness;

    #[test]
    fn every_page_draws_in_both_casts() {
        let dir = std::env::temp_dir().join(format!("ncf-gallery-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::env::set_var("XDG_DATA_HOME", &dir);
        let mut h = Harness::new(1320.0, 900.0);
        let mut shell = Shell::new(INFO);
        shell.look.check_updates = false;
        let mut app = app::start(&h.ctx, &mut shell, |_, _| Gallery::new(0));
        for light in [false, true] {
            shell.set_light(light);
            for section in 0..SECTIONS.len() {
                app.section = section;
                h.frames(3, |ctx| app::frame(ctx, &mut app, &mut shell));
            }
        }
        app.menu_open = true;
        app.section = 2;
        h.frames(3, |ctx| app::frame(ctx, &mut app, &mut shell));
        shell.ask("Delete Launch notes?", "It goes to the bin.", "Delete", true, "delete");
        h.frames(3, |ctx| app::frame(ctx, &mut app, &mut shell));
        app.answer("delete", None, &mut shell);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
