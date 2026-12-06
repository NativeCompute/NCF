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

const SECTIONS: [(&str, Icon); 9] = [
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
    moved: bool,
    cloud: Option<ncf::cloud::fake::Demo>,
    cloud_part: String,
}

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
            moved: false,
            cloud: None,
            cloud_part: String::new(),
        }
    }
}

fn block(ui: &mut egui::Ui, title: &str, call: &str, body: impl FnOnce(&mut egui::Ui)) {
    let p = pal();
    ui.horizontal(|ui| {
        ui::hud(ui, title, Some(p.text_2));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(egui::RichText::new(call).font(theme::font_mono(theme::T_MICRO + 1.0)).color(p.text_3));
        });
    });
    ui.add_space(8.0);
    body(ui);
    ui.add_space(14.0);
    ui::separator(ui);
    ui.add_space(10.0);
}

impl NcfApp for Gallery {
    fn title_extras(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        let light = !pal().dark;
        if ui::icon_button(ui, if light { Icon::Moon } else { Icon::Sun }, if light { "Dark" } else { "Light" }, 28.0) {
            shell.set_light(!light);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, shell: &mut Shell) {
        let full = ui.available_rect_before_wrap();
        let nav = Rect::from_min_size(full.min + Vec2::new(0.0, 12.0), Vec2::new(196.0, full.height() - 12.0));
        let mut n = ui.new_child(egui::UiBuilder::new().max_rect(nav).layout(Layout::top_down(Align::Min)));
        ui::eyebrow(&mut n, &format!("NCF {}", ncf::VERSION));
        n.add_space(10.0);
        if let Some(k) = ui::vertical_tabs(&mut n, &SECTIONS, self.section) {
            self.section = k;
        }
        let maker = Rect::from_min_max(Pos2::new(nav.left(), nav.bottom() - 24.0), nav.right_bottom());
        if ui::maker_line(&mut n, maker, false, "NCF") {
            shell.open_url(ncf::NATIVECOMPUTE_URL);
        }

        let pane = Rect::from_min_max(Pos2::new(nav.right() + 28.0, full.top() + 12.0), full.max);
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(pane).layout(Layout::top_down(Align::Min)));
        let (name, _) = SECTIONS[self.section];
        ui::eyebrow(&mut c, &format!("Gallery · {}", if pal().dark { "dark" } else { "light" }));
        ui::giant_fit(&mut c, name, 52.0, 28.0, pane.width());
        c.add_space(14.0);
        egui::ScrollArea::vertical().id_salt(("gallery", self.section)).auto_shrink([false, false]).show(&mut c, |ui| {
            ui.set_max_width(ui.available_width() - 18.0);
            match self.section {
                0 => self.type_page(ui),
                1 => self.controls_page(ui, shell),
                2 => self.surfaces_page(ui),
                3 => self.colour_page(ui),
                4 => self.icons_page(ui),
                5 => self.marks_page(ui),
                6 => self.notices_page(ui, shell),
                7 => self.motion_page(ui),
                _ => self.cloud_page(ui, shell),
            }
        });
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
        block(ui, "Buttons", "ui::button(ui, label, icon, accent) · ui::quiet_button", |ui| {
            ui.horizontal(|ui| {
                ui::button(ui, "New item", Some(Icon::Plus), true);
                ui::button(ui, "Export", Some(Icon::Download), false);
                ui::button(ui, "Cancel", None, false);
                ui::quiet_button(ui, "Skip", None);
            });
        });
        block(ui, "Icon buttons", "ui::icon_button(ui, icon, tip, 28.0)", |ui| {
            ui.horizontal(|ui| {
                for (icon, tip) in [(Icon::Search, "Search"), (Icon::Settings, "Settings"), (Icon::Trash, "Delete"), (Icon::More, "More")] {
                    ui::icon_button(ui, icon, tip, 28.0);
                }
            });
        });
        block(ui, "Ribbon", "ui::ribbon_button(ui, icon, label, tip, on)", |ui| {
            ui.horizontal(|ui| {
                ui::ribbon_button(ui, Icon::Bold, "Bold", &format!("Bold · {}+B", ncf::OS.command_key()), true);
                ui::ribbon_button(ui, Icon::Italic, "Italic", &format!("Italic · {}+I", ncf::OS.command_key()), false);
                ui::ribbon_button(ui, Icon::List, "List", "List", false);
            });
        });
        block(ui, "Chips and links", "ui::chip · ui::chip_button · ui::link", |ui| {
            ui.horizontal(|ui| {
                ui::chip(ui, "Draft", None);
                ui::chip(ui, "Shared", Some(pal().group(2)));
                ui::chip_button(ui, "+ Tag");
                ui.add_space(12.0);
                if ui::link(ui, "nativecompute.net") {
                    shell.open_url(ncf::NATIVECOMPUTE_URL);
                }
            });
        });
        block(ui, "Field", "ui::field(ui, &mut text, hint, width)", |ui| {
            ui.horizontal(|ui| {
                ui::field(ui, &mut self.name, "Name", 240.0);
                ui::field(ui, &mut self.note, &format!("Search · {}+F", ncf::OS.command_key()), 240.0);
            });
        });
        block(ui, "Switches", "ui::toggle · ui::toggle_row", |ui| {
            ui::toggle_row(ui, "Check for updates", "Once a day, from GitHub releases.", &mut self.on);
            ui::toggle_row(ui, "Compact cards", "One line per item.", &mut self.off);
        });
        block(ui, "Slider", "ui::slider(ui, &mut value, 0.0..=1.0)", |ui| {
            ui.set_max_width(420.0);
            ui::slider(ui, &mut self.level, 0.0..=1.0);
        });
        block(ui, "Tags", "ui::tag(ui, text, tone) · ui::live_tag", |ui| {
            ui.horizontal(|ui| {
                ui::tag(ui, "Night", Some(1));
                ui::tag(ui, "Day", Some(2));
                ui::tag(ui, "Dawn", Some(0));
                ui::tag(ui, "Draft 2", None);
                ui::live_tag(ui, "Live");
            });
        });
        block(ui, "Select and stat chips", "ui::select_button · ui::stat_chip", |ui| {
            ui.horizontal(|ui| {
                ui::select_button(ui, "Element", "Action");
                ui.add_space(12.0);
                ui::stat_chip(ui, "1", "page");
                ui::stat_chip(ui, "117", "words");
            });
        });
        block(ui, "Segmented tabs", "ui::seg_tabs(ui, &tabs, current, Some(width))", |ui| {
            let tabs = [
                ui::SegTab { label: "Scenes", icon: None, count: None, dot: false },
                ui::SegTab { label: "Notes", icon: None, count: Some(3), dot: false },
                ui::SegTab { label: "Changes", icon: None, count: None, dot: true },
                ui::SegTab { label: "Cast", icon: None, count: None, dot: false },
            ];
            if let Some(k) = ui::seg_tabs(ui, &tabs, self.seg.min(3), Some(320.0)) {
                self.seg = k;
            }
        });
        block(ui, "Segmented and tabs", "ui::segmented · ui::tabs", |ui| {
            if let Some(k) = ui::segmented(ui, &[("Grid", Icon::Grid), ("List", Icon::List), ("Graph", Icon::Graph)], self.seg) {
                self.seg = k;
            }
            ui.add_space(10.0);
            if let Some(k) = ui::tabs(ui, &["Dark", "Light", "System"], self.tab) {
                self.tab = k;
            }
        });
        block(ui, "Dropdown and menu", "ui::dropdown · ui::popover_frame · ui::menu_item", |ui| {
            let resp = ui::dropdown(ui, Icon::List, &self.menu_pick, self.menu_open, 200.0);
            if resp.clicked() {
                self.menu_open = !self.menu_open;
                self.opened_on = shell.frame_no;
            }
            if self.menu_open {
                let mut rects = vec![resp.rect];
                egui::Area::new(egui::Id::new("gallery-menu")).order(egui::Order::Foreground).fixed_pos(resp.rect.left_bottom() + Vec2::new(0.0, 4.0)).show(ui.ctx(), |ui| {
                    ui::popover_frame().show(ui, |ui| {
                        ui.set_width(200.0 - 8.0);
                        for (label, icon) in [("Newest first", Icon::History), ("A to Z", Icon::List), ("Starred", Icon::Star)] {
                            if ui::menu_item(ui, &mut rects, label, icon, false) {
                                self.menu_pick = label.into();
                                self.menu_open = false;
                            }
                        }
                        if ui::menu_item(ui, &mut rects, "Clear all", Icon::Trash, true) {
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
        block(ui, "Cards", "theme::surface(painter, rect, R_LG, Lift::Rest)", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                for (i, title) in ["Quarterly plan", "Launch notes", "Field guide"].iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(220.0, 112.0), Sense::click());
                    let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), anim::HOVER);
                    let lift = if hot > 0.5 { theme::Lift::Float } else { theme::Lift::Rest };
                    theme::surface(ui.painter(), rect, theme::R_LG, lift);
                    let painter = ui.painter();
                    painter.circle_filled(rect.left_top() + Vec2::new(24.0, 26.0), 5.0, p.bright(i));
                    ui::eyebrow_text(painter, rect.left_top() + Vec2::new(36.0, 26.0), &format!("Item {}", i + 1), p.text_3);
                    painter.text(rect.left_top() + Vec2::new(20.0, 56.0), egui::Align2::LEFT_CENTER, *title, theme::font_bold(theme::T_BODY + 1.0), p.text);
                    painter.text(rect.left_top() + Vec2::new(20.0, 80.0), egui::Align2::LEFT_CENTER, "Edited today", theme::font(theme::T_SM), p.text_2);
                }
            });
        });
        block(ui, "Tiles", "theme::tile(painter, rect, R_XL, i) · ui::big_number", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                for (i, (label, num, note)) in [("Pages", "112", "across 6 scripts"), ("This session", "1,240", "words written"), ("Goal", "80%", "of 1,500 words"), ("Scenes", "48", "in the library")].iter().enumerate() {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(200.0, 150.0), Sense::hover());
                    theme::tile(ui.painter(), rect, theme::R_XL, i);
                    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(22.0)).layout(Layout::top_down(Align::Min)));
                    let w = ui::eyebrow_width(c.ctx(), label);
                    let (r, _) = c.allocate_exact_size(Vec2::new(w, 14.0), Sense::hover());
                    ui::eyebrow_text(c.painter(), r.left_center(), label, theme::wash(p.on_tile, 200));
                    c.add_space(10.0);
                    ui::big_number(&mut c, num, 44.0, p.on_tile);
                    c.label(egui::RichText::new(*note).font(theme::font(theme::T_SM)).color(theme::wash(p.on_tile, 215)));
                }
            });
        });
        block(ui, "Glass", "ui::pill_bar(ui, |ui| ..) · theme::glass", |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(620.0), 96.0), Sense::hover());
            theme::wallpaper(ui.painter(), rect, theme::R_LG);
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(22.0, 26.0))).layout(Layout::left_to_right(Align::Center)));
            ui::pill_bar(&mut c, |ui| {
                ui::segmented(ui, &[("Write", Icon::Pencil), ("Cards", Icon::Grid), ("Read", Icon::Book)], 0);
                ui::rule(ui, 18.0);
                ui::ribbon_button(ui, Icon::Bold, "", "Bold", false);
                ui::ribbon_button(ui, Icon::Italic, "", "Italic", false);
                ui::ribbon_button(ui, Icon::Star, "Starred", "", true);
            });
        });
        block(ui, "Glass sidebar", "ui::side_link · ui::side_section · ui::search_trigger", |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(620.0), 220.0), Sense::hover());
            theme::wallpaper(ui.painter(), rect, theme::R_LG);
            let side = Rect::from_min_size(rect.min + Vec2::new(16.0, 16.0), Vec2::new(220.0, rect.height() - 32.0));
            ui.painter().rect_filled(side, egui::Rounding::same(theme::R_LG), p.glass);
            ui.painter().rect_stroke(side.shrink(0.5), egui::Rounding::same(theme::R_LG), egui::Stroke::new(1.0_f32, p.glass_line));
            theme::glass_highlight(ui.painter(), side, theme::R_LG);
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(side.shrink(10.0)).layout(Layout::top_down(Align::Min)));
            ui::side_link(&mut c, Icon::Home, "Home", None, false);
            ui::side_link(&mut c, Icon::File, "Crossfire", Some("open"), true);
            ui::side_link(&mut c, Icon::Star, "Starred", Some("3"), false);
            ui::side_section(&mut c, "Cloud");
            ui::side_link(&mut c, Icon::Cloud, "My cloud", None, false);
            let mut t = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(side.right() + 20.0, side.top()), Pos2::new(rect.right() - 16.0, side.top() + 40.0))).layout(Layout::left_to_right(Align::Center)));
            let w = t.available_width().min(340.0);
            ui::search_trigger(&mut t, w, "Search or jump to…", &format!("{}+K", ncf::OS.command_key()));
        });
        block(ui, "Section and separator", "ui::section(ui, label) · ui::separator(ui)", |ui| {
            ui::section(ui, "Motion");
            ui::caption(ui, "A section label groups the rows under it.");
            ui::separator(ui);
        });
        block(ui, "Focus ring", "theme::focus_ring(painter, rect)", |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(160.0, 34.0), Sense::hover());
            ui.painter().rect_filled(rect, egui::Rounding::same(rect.height() * 0.5), p.panel_2);
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "Keyboard focus", theme::font_semi(theme::T_SM), p.text);
            theme::focus_ring_r(ui.painter(), rect, rect.height() * 0.5);
        });
        block(ui, "Empty state", "ui::empty_state(ui, icon, title, body, action)", |ui| {
            ui::empty_state(ui, Icon::File, "Nothing here yet", "Make your first item and it shows up here.", Some("New item"));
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
        block(ui, "Notices", "shell.say · shell.ok · shell.warn", |ui| {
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
    app::run_with(shell, move |_ctx, shell| {
        let mut g = Gallery::new(section);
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
        app.section = 1;
        h.frames(3, |ctx| app::frame(ctx, &mut app, &mut shell));
        shell.ask("Delete Launch notes?", "It goes to the bin.", "Delete", true, "delete");
        h.frames(3, |ctx| app::frame(ctx, &mut app, &mut shell));
        app.answer("delete", None, &mut shell);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
