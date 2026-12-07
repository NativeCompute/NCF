# Components

Every component NCF ships, for the desktop (`ncf` crate) and the web (`web/ncf.css` and `web/ncf.js`). Each entry gives the Rust call, the HTML, and when to use it.

The screenshots come from the desktop gallery (`cargo run -p ncf-gallery`, or `tools/shots.sh` to write them all). Its first page, **Mesh**, mirrors the concept's Components view block for block (`cargo run -p ncf-gallery -- --section mesh`), so it can be checked against `docs/reference/components-*.png`.

| Mesh page, light | Mesh page, dark |
|---|---|
| ![Mesh page, light](shots/mesh-light.png) | ![Mesh page, dark](shots/mesh-dark.png) |

The web gallery is `web/gallery.html`: open it in a browser. On this branch the web keeps the v0.5.1 look.

| Web, dark | Web, light | Web, phone |
|---|---|---|
| ![Web gallery, dark](shots/web-dark.png) | ![Web gallery, light](shots/web-light.png) | ![Web gallery, phone](shots/web-phone.png) |

```rust
use ncf::prelude::*;
```

brings in `ui`, `theme`, `pal`, `anim`, `Icon`, `AppInfo`, `AppMark`, `slab`, `line`, `NcfApp`, `Shell`, `Deck`, `Tone` and `egui`.

---

## Type

![Type](shots/type-dark.png)

| Component | Rust | HTML | Use when | Don't use when |
|---|---|---|---|---|
| Giant | `ui::giant(ui, "Your items", 46.0)` | `<h1 class="giant"><span class="fit" data-fit>Gallery</span></h1>` | The page or window title. One per screen. | Anything under 26 px, or more than one per screen. |
| Giant, fitted | `ui::giant_fit(ui, name, 46.0, 28.0, width)` | `data-fit` on a `.fit` span | The title is something a person typed and could be long. | The text is fixed and known to fit. |
| Eyebrow | `ui::eyebrow(ui, "Continue writing")` | `<p class="eyebrow">…</p>` above the title | The one capitals style: a short label above a tile's title. | Sentences, or anything a person reads twice. |
| Heading | `ui::heading(ui, "Recent work")` | `<h2 class="h2">`, `<h3 class="h3">` | A section or card title. | The screen title (use giant). |
| Body | `ui::body(ui, text)` | `<p>`, `<p class="lead">`, `<p class="sec">` | Explanations and descriptions. | Labels on controls. |
| Caption | `ui::caption(ui, text)` | `<p class="sec">` at `--t-meta` | Metadata under an item: dates, sizes, paths. | Anything a person must read to act. |
| Label | `ui::hud(ui, "Up to date · 0.4.0", None)` | `<span class="hud">` | Versions, counts, live values, in sentence case with figures that line up. | Running text or anything over one line. |
| Tag | `ui::tag(ui, "Night", Some(1))` | `.tag`, `.tag--night` | A short label on an item: time of day, act, type. | Actions (use a chip button). |
| Link | `ui::link(ui, "nativecompute.net")` | `<a class="link">` | Leaving the app or going to another page. | Actions inside the app (use a button). |

Long text inside a fixed width goes through `ui::elide_to_width(ctx, text, font, tracking, width)`. It measures the real glyphs and cuts at a word with an ellipsis. Never cut by character count.

---

## Buttons

![Controls](shots/controls-dark.png)

```rust
ui::Btn::primary("New script").icon(Icon::Plus).show(ui);
ui::Btn::new("Export").size(ui::Size::Sm).tip("Export", Some(&chord)).show(ui);
ui::Btn::danger("Delete script").show(ui);
ui::Btn::primary("Saving…").busy(true).show(ui);
```

| Component | Rust | HTML | Use when |
|---|---|---|---|
| Primary | `ui::Btn::primary(label)`, or `ui::button(ui, label, icon, true)` | `<button class="btn btn--primary">` | The one action the screen exists for. |
| Secondary | `ui::Btn::new(label)`, or `ui::button(ui, label, icon, false)` | `<button class="btn btn--ghost">` | Every other action. |
| Ghost | `ui::Btn::ghost(label)`, or `ui::quiet_button(ui, label, icon)` (Ghost, small) | `<button class="btn btn--quiet">` | Tertiary actions: cancel, skip, show more. |
| Danger | `ui::Btn::danger("Delete script")`; `shell.ask(.., danger: true, ..)` draws it | `<button class="btn btn--danger">` inside `.confirm` | Only for the action that deletes, in a confirmation. Name the action; never "OK". |
| Busy | `.busy(true)` | n/a | The action is running. The label is your verb with "…"; the button ignores clicks. |
| Disabled | `.enabled(false)` | `disabled` | The action exists but cannot run now. Drawn at 45% with no press nudge. |
| Icon button | `ui::icon_button(ui, Icon::Settings, "Settings", ui::ICON_BUTTON)`, `ui::icon_button_chord(ui, icon, name, &chord, size)` | `<button class="icon-btn" aria-label="…">` with a `.tip` | A frequent action with a well-known icon. The name is required; it is the tooltip. |
| Ribbon button | `ui::ribbon_button(ui, Icon::Bold, "Bold", "Bold · Ctrl+B", on)` | n/a | A toggle in an editing toolbar. |

- **Sizes** (`ui::Size`): `Sm` 32 tall with 12 px sides and 13 px text, `Md` 38 with 16 and 14 (the default, `ui::BUTTON_H`), `Lg` 46 with 22 and 15. Icons are 14, 16 and 18 with an 8 px gap. Corners are `R_SM`.
- **Colours** (`ui::button_colors(kind, hot)`):

  | Kind | Fill | Border | Text | Hover |
  |---|---|---|---|---|
  | Primary | `signal` | none, plus the `btn` shadow | `ink` | `signal_deep` |
  | Secondary | `deep` | `line_strong` | `text` | `hover` fill |
  | Ghost | none | none | `text_2` | `hover` fill, `text` |
  | Danger | `danger` | none | `on_danger` | 10% deeper, so the text keeps 4.5:1 |

- **Icon buttons** are 38 square (`ui::ICON_BUTTON`) or 32 (`ui::ICON_BUTTON_SM`), `R_SM`, in `text_2` with a `hover` fill. Their icon is 18 or 16 (`ui::icon_side`).
- **Every control** nudges 1 px down while pressed, fades in its hover over 150 ms, and draws the focus ring (below) only for keyboard focus.
- `ui::button_response`, `ui::button_sized` and `ui::icon_button_response` return the `egui::Response` when you need hover or position.

---

## Tooltips and keycaps

| Component | Rust | Use when |
|---|---|---|
| Tooltip | `ui::tip(resp, "More", Some(&chord))`, or `.tip(..)` on `Btn` | Any control whose label is an icon. The text reads "Name · Ctrl+K", built from `keys::label`. |
| Keycap | `keys::cap(ui, &chord)`, `keys::cap_text(ui, "Esc")`; `keys::cap_at(painter, rect, text)` to paint one | A shortcut shown in a menu, a field or a hint. |

- **Tooltips** sit 8 px below the target and flip above it near the bottom of the window (`ui::tip_rect`). They are `tooltip` with `tooltip_text`, 12 px 500, padding 7 / 9, `R_XS`, and they wait for egui's hover delay. NCF draws them itself; `theme::apply` also styles egui's own tooltips to match.
- **Keycaps** are 18 tall, 11 px 500 in `text_2` on `sunken` with a `line` border and radius 6. The text always comes from `keys::label`, so it names the keys of the platform the app runs on.

---

## Chips, tags and figures

| Component | Rust | HTML | Use when |
|---|---|---|---|
| Chip | `ui::chip(ui, "Draft 3", ui::Chip::Neutral)`, `ui::Chip::Info` | `.card-flag` | A state on an item that a person can act on, such as a revision colour. |
| Chip button | `ui::chip_button(ui, "+ Draft")` | n/a | Adding a chip. |
| Tag | `ui::tag(ui, "Night", Some(0))`, `ui::tag(ui, "Unsorted", None)` | `.tag`, `.tag--night` | A short label on a row or card: time of day, act, type. |
| Figure | `ui::stat(ui, "112", "pages")` | `.stat-chip` | A count in a status line. A bold number and a plain unit, with no pill. |

- **Chips** are 24 tall pills with 9 px sides and 12 px 600 text. Neutral has a `line` border and `text_2`; Info is `info_soft` with `info_text`.
- **Tags** are 20 tall, 7 px sides, radius 6, 11 px 600, in the `tag_soft` / `tag_text` pair for their tone (`pal().tag(tone)`). `None` is `sunken` with `text_2`.
- Nothing carries a status dot. Static text gets no pill.

---

## Inputs

![Fields](shots/controls-light.png)

```rust
ui::Field::new(&mut self.email)
    .label("Email")
    .hint("you@studio.com")
    .error(bad.then_some("Add the part after @, like sam@studio.com"))
    .show(ui);
```

| Component | Rust | HTML | Use when |
|---|---|---|---|
| Field | `ui::Field::new(&mut text).label("Title").hint("Untitled script").show(ui)`, or `ui::field(ui, &mut text, hint, width)` | `<div class="field"><label>…</label><input class="input"><p class="hint">…</p></div>` | One line of text. Always give a visible label; the hint is only a format example. |
| Field with an error | `.error(Some("…"))` | `data-invalid="true"` on `.field`, `<p class="error">` | The value cannot be used. Say how to fix it, without blaming the person. |
| Search field | `ui::search_field(ui, &mut text, "Find in this script", Some(&chord), width)`, or `.icon(Icon::Search).chord(Some(&chord))` | n/a | Filtering or finding. The keycap shows the shortcut. |
| Field grid | `ui::field_grid(ui, count, \|ui, i\| …)` | n/a | Several short fields side by side. Columns are at least 220 wide with 16 px gaps, and wrap. |
| Select | `ui::select(ui, value, width)` | `<select class="select">` | A value picked from a list, shown like a field. Open a menu on click. |
| Select button | `ui::select_button(ui, "Sort", value)` | `.select` | A dropdown whose current value matters more than its name: "Sort **Newest** ⌄". |
| Text area | `egui::TextEdit::multiline`, styled by `theme::apply` | `<textarea class="textarea">` | Several lines. |
| Switch | `ui::toggle(ui, &mut on)` | `<span class="switch"><input type="checkbox"><span></span></span>` | On or off, applied at once. |
| Switch row | `ui::toggle_row(ui, "Compact cards", "One line per item.", &mut on)` | `<label class="check">` | A setting with a label and one line of detail. The whole row is clickable. |
| Slider | `ui::slider(ui, &mut v, 0.0..=1.0)` | `<input type="range">` (filled by `ncf.js`) | A value on a continuous scale. Show the value in the label. |
| Swatch | `ui::swatch(ui, colour, "Blue", selected, None)` | n/a | Picking a group colour. |

- **Fields** are 38 tall, `R_SM`, `field` with a `control_line` border, 14 px 500 text and 12 px sides (38 with an icon). On focus the border turns `signal` with a 3 px `signal_soft` halo; with an error it is `danger` with a `danger_soft` halo and a 12 px `danger_hi` line below. The label is 13 px 600 `text_2`, 6 px above.
- **Switches** are 44×26 with a 20 px knob inset 3: a `switch_off` track with a white knob, or a `signal` track with an `ink` knob. The knob slides in 150 ms.

---

## Segmented control

| Component | Rust | HTML | Use when |
|---|---|---|---|
| Segmented | `ui::seg_tabs(ui, &tabs, current, None)` with `ui::SegTab::new("Write")` or `SegTab { label, icon, count }` | `.seg` | Two to five views of the same thing. |
| Full width | `ui::seg_tabs(ui, &tabs, current, Some(width))` | `.seg` | Tabs across a panel. They share the width equally, or fit their text when it is too narrow. |
| Small | `ui::seg_tabs_sized(ui, &tabs, current, width, ui::Size::Sm)` | n/a | Inside a toolbar or settings row. |
| Plain lists | `ui::tabs(ui, &["Dark", "Light"], i)`, `ui::segmented(ui, &[("Grid", Icon::Grid), …], i)` | `<div class="tabs" role="tablist">` | The same control from a list of labels. |
| Vertical tabs | `ui::vertical_tabs(ui, &[("Appearance", Icon::Palette), …], i)` | n/a | The left rail of a settings window (150 wide, 36 px items). |

- The track is `sunken` with a `line` border, `R_MD`, 3 px padding and 2 px gaps. Segments are 32 tall (small 28), radius 9, 13 px 600 in `text_2`.
- The current segment is `seg_on` with a `line_strong` ring, the `seg` shadow and `text`; it fades in over 150 ms. A count is an 11 px 700 badge in `signal` with `ink`.

---

## Menus and popovers

```rust
let resp = ui::select_button(ui, "Sort", &self.sort);
if resp.clicked() {
    self.open = !self.open;
    self.opened_on = shell.frame_no;
}
if self.open {
    let mut rects = vec![resp.rect];
    let width = ui::menu_width(ui, &["Newest first", "A to Z", "Clear all"]);
    egui::Area::new(egui::Id::new("sort-menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(resp.rect.left_bottom() + egui::vec2(0.0, ui::MENU_OFFSET))
        .show(ui.ctx(), |ui| {
            ui::popover_frame().show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = ui::MENU_GAP;
                if ui::MenuItem::new("Newest first").icon(Icon::History).selected(self.sort == "Newest first").show(ui, &mut rects) { … }
                ui::MenuItem::new("Copy link").icon(Icon::Link).chord(Some(&copy)).show(ui, &mut rects);
                ui::menu_separator(ui);
                if ui::MenuItem::new("Clear all").icon(Icon::Trash).danger(true).show(ui, &mut rects) { … }
            });
        });
    if (ui::Dismisser { opened_on: self.opened_on }).should_close(ui.ctx(), shell.frame_no, &rects) {
        self.open = false;
    }
}
```

- **The popover** (`ui::popover_frame`) is `menu_bg` with a `line_strong` border, `R_MD`, the `float` shadow and 6 px padding. `ui::menu_width` gives at least 218 and at most 320.
- **Items** are 34 tall, `R_XS`, 13 px 500 with 10 px sides and a `hover` fill. `.chord()` puts a keycap on the right, `.selected()` is `signal_soft` with `signal_hi` and a check, `.danger()` is `danger_hi`, and `.enabled(false)` greys an item that cannot run now. Keep it visible so people learn it exists.
- `ui::menu_item(ui, &mut rects, label, icon, critical)` and `ui::menu_item_enabled` are the short forms. Put a danger item last, after `ui::menu_separator`.
- `ui::dropdown(ui, icon, label, open, width)` is the older trigger, drawn like `select_button`.

---

## Surfaces

![Surfaces](shots/surfaces-dark.png)

| Component | Rust | HTML | Use when |
|---|---|---|---|
| Panel | `theme::panel_box().show(ui, \|ui\| …)` or `theme::panel(painter, rect)` | `<div class="panel panel-pad">` | Grouping related content. |
| Tile | `ui::tile(ui, clickable, \|ui\| …)`, with `ui::tile_header(ui, "Recent", Some("See all"))` and `ui::link_arrow(ui, "Open where you left off")` | `<article class="card">` | A block on a home screen. A clickable tile takes a `line_strong` border on hover. |
| Row | `ui::Row::new(title).caption(..).lead(ui::Lead::Cover(id)).trailing(ui::Trailing::Chip(..)).selected(on).show(ui)` | n/a | An item in a list: a script with its cover, a numbered scene, a person. |
| Lane | `ui::lane(ui, "Act one", group, Some(count), \|ui\| …)` | n/a | A column on a board. The header has a 3×14 bar in the group colour. |
| Card | `ui::Card { number, title, line, tag, dragging }.show(ui)` | `.card` | An item on a board. It senses drags; moving it is the app's job. `dragging` draws it at 50%. |
| Note | `ui::Note { initials, avatar, name, text, when }.show(ui)` | n/a | A comment on a scene or a line. |
| Avatar | `ui::avatar(painter, rect, "SK", i)` | n/a | A person, in one of the four avatar colours. |
| Update box | `ui::update_box(ui, "Downloading the update", "0.5.2 · 64%", Some(0.64))` | n/a | A download or long task in a panel. |
| Floating bar | `ui::pill_bar(ui, \|ui\| ..)` | the site header | Tools that float above the content. It is solid `menu_bg`; there is no blur. |
| Sidebar link | `ui::side_link(ui, Icon::Home, "Home", Some("3"), on)`, `ui::side_section(ui, "Cloud")` | `.side-link` | Places in a sidebar. The current one is `nav_on` with a hairline ring. |
| Search trigger | `ui::search_trigger(ui, width, "Search or jump to…", "Ctrl+K")` | `.find-btn` | The title bar's way into the command palette. |
| Dialog | `ui::dialog(ctx, "rename", &ui::Dialog { title: "Rename script", small: true }, \|ui\| body, \|ui\| footer)` | `.confirm` | A short form or choice that blocks the screen. Returns `DialogOut::Close` on Esc, the scrim or the close button. |
| Empty state | `ui::empty_state(ui, Icon::File, title, body, Some("New script"))` | `.empty` | A list or screen with nothing in it yet. Say what will appear and offer the one action. |
| Section label | `ui::section(ui, "Where things live")` | `<p class="hud">01 / Section</p>` in `.section-head` | Grouping rows in settings or a long page. |
| Separator | `ui::separator(ui)` | `<hr>` or a hairline border | Between groups of rows. |
| Spec list | n/a | `<dl class="spec">`, `<dl class="facts">` | Pairs of label and value. |
| FAQ | n/a | `<div class="faq"><details>…</details></div>` | Questions and answers. |
| Focus ring | `ui::focus(ui, &resp, rect, radius)`; `theme::focus_ring_r(painter, rect, radius)` to paint one | automatic on `:focus-visible` | Any control you draw yourself. It is 2 px of `focus`, 2 px out, following the corners, and only shows after Tab. |
| Scrim | `ui::scrim(ctx, id, t)` | `.tray-scrim` | Behind a modal window. |

- **Tiles** are `deep` with a `line` border, `R_LG`, 22 px padding and 10 px gaps, with no shadow. `theme::tile(painter, rect, radius, i)` paints the same plain surface; `i` is ignored.
- **Rows** have 10 px padding, 12 px gaps, `R_MD` and a `hover` fill. Leads: `Lead::Cover(id)` (a 40×52 mesh cover), `Lead::Number(n)` (a 28 px badge that becomes `theme::marker` when selected), `Lead::Avatar(initials, i)` and `Lead::Icon(icon)`. Trailing: `Trailing::Chip`, `Trailing::Tag` or `Trailing::Text`. A selected row is `nav_on` with an inset `line` ring.
- **Lanes** are `lane_bg`, `R_LG`, 8 px padding and 10 px gaps. **Cards** are `deep` with a `line` border, `R_MD` and 14 px padding.
- **Notes** and the update box are `panel_2` with a `line` border, `R_MD`.
- **Dialogs** are 680 wide (420 when small), `R_XL`, `menu_bg` with a `line_strong` border and the `lift` shadow. The header (18 / 16 padding) has the title and a close button over a `line`; the footer (18 / 14) has the buttons right-aligned with 10 px gaps, the primary last.

---

## Mesh and grain

![Colour](shots/colour-dark.png)

Colour is light, not paint: it appears only as the mesh, and only on the hero, covers, the app mark, empty states, progress bars and the selected-row marker. Apps call these and never build gradients themselves.

| Component | Rust | Use when |
|---|---|---|
| Hero | `theme::mesh(painter, rect, theme::R_LG, MeshKind::Hero)`, then the eyebrow, greeting and body in #FAFAFA at 75%, 100% and 86% | The one big greeting at the top of a home screen. Radius 18, padding 34, at least 250 tall. |
| Cover | `theme::mesh(painter, rect, theme::R_XS, theme::cover_for(id))`, 40×52, with a white 700 initial at 18 | An item in a list. `cover_for` hashes the id, so an item keeps its cover. |
| App mark | `theme::mesh(painter, rect, 7.0, MeshKind::Mark)`, 22×22 | The mark in the title bar. |
| Empty state | `theme::mesh(painter, rect, theme::R_MD, MeshKind::Empty)` and a 1px `line` border | Behind an empty list or screen. It is drawn on `deep`, the tile surface. |
| Progress | `theme::gradient_bar(painter, rect, fraction)`, 8 tall | Progress through a piece of work. |
| Selected marker | `theme::marker(painter, rect)`, 24×24, with a white 700 number at 11 | The number badge of the selected row. |

**How it is drawn:**
- `theme::mesh_image(kind, size_px, ppp, &pal)` renders a mesh on the CPU:
  - blobs as CSS-style radial gradients sized to the farthest corner;
  - the hero's legibility scrim;
  - the grain, baked in with the overlay formula.

  It blends in sRGB, as the browser draws the concept.
- `theme::mesh` uploads the result as a texture and keeps it until its key changes. The key is the kind, the size rounded up to 8 px, the cast and the display scale. Textures unused for 300 frames are dropped.
- `theme::grain()` is a fixed, tileable 256 px tile (two texels per point) of three-octave gradient noise at 0.85 cycles per point. It is mapped to alpha `1.4n − 0.35`, as in the concept.

The tests check that:
- hero text reads at 4.5:1 in both casts;
- moving the mouse makes no texture;
- the grain never changes.

**Compare with the reference.** `tools/compare.sh` puts our image beside a reference crop, writes a difference image, and prints the RMSE after an optional blur:

```sh
cargo run -p ncf-gallery -- --write-mesh /tmp/mesh
tools/compare.sh /tmp/mesh/hero-light.png docs/reference/home-light.png /tmp/hero.png --ours-crop 1276x500+960+0 --ref-crop 1276x500+1482+162 --blur 3
```

That crop is the right-hand part of the hero, which has no text. The whole hero is at `2236x500+522+162` in `home-*.png`, and the covers are 80×104 at x 588 (y 1244, 1400 and 1556).

---

## Notices and confirmation

![Notices](shots/notices-dark.png)

**Toasts** sit at the bottom right, 20 px from the edges, stacked 8 px apart. Each is `toast_bg` with `toast_text`, `R_MD` and the `float` shadow: a tone icon (`Check` in `toast_ok`, `Warning` in `warn`, `Info`), the title in 500 and the body. `shell.offer` adds one action on the right, such as Undo. They rise 8 px in over 200 ms and drop 6 px out over 300 ms (`alerts::toast_motion`), and leave on their own.

**Confirmations** are a 420-wide box over a scrim: `menu_bg`, `R_XL`, the `lift` shadow. A 44 px icon chip by tone (`danger_soft` with `danger_hi` for danger), the title, one sentence of body, then Cancel and the answer button below a hairline. The answer is a danger button when `danger` is true, and it names the action. Esc always cancels. **Enter does nothing on a danger confirmation**; on any other it answers yes (`alerts::enter_confirms`). A prompt's field takes its own Enter.

| Component | Rust | Web | Use when |
|---|---|---|---|
| Info | `shell.say(title, body)` | `NCF.toast("Saved.")` | Something happened that a person might want to know. |
| Done | `shell.ok(title, body)` | `NCF.toast("Exported.", { label: "Open", run })` | An action finished. |
| Offer | `shell.offer(title, body, "Undo", action)`, then handle `action` in `NcfApp::answer` | `NCF.toast(…, { label, run })` | An action finished and has a next step or an undo. |
| Warning | `shell.warn(title, body)` | `NCF.toast(…)` | Something failed. Say what and what to do. |
| Confirm | `shell.ask(title, body, yes, danger, action)`, then handle `action` in `NcfApp::answer` | `await NCF.confirm({ title, body, yes, danger })` | Before anything that cannot be undone. |
| Tray | n/a | `<div class="tray-root" data-tray>`, opened by `data-tray-open="id"` or `NCF.tray.open(id)` | A slide-over panel for detail or a form on the web. |
| Banner | n/a | `<div class="banner">` | One persistent line at the top of a form. |

Outside `ncf::app`, an app can own a `Deck<A>` directly and call `deck.show(ctx)` each frame.

---

## Window shell

`ncf::app::run` draws the whole window. The app fills the regions it asks for through optional `NcfApp` methods; an app that adds none gets the title bar and one stage below it.

```rust
impl NcfApp for App {
    fn parts(&self, shell: &Shell) -> Parts { Parts::ALL }
    fn crumb(&self) -> Option<String> { Some(self.script.title.clone()) }
    fn sidebar(&mut self, ui: &mut egui::Ui, shell: &mut Shell) { … }
    fn toolbar(&mut self, left: &mut egui::Ui, right: &mut egui::Ui, shell: &mut Shell) { … }
    fn ui(&mut self, ui: &mut egui::Ui, shell: &mut Shell) { … }
    fn inspector(&mut self, ui: &mut egui::Ui, shell: &mut Shell) { … }
    fn status_bar(&mut self, left: &mut egui::Ui, right: &mut egui::Ui, shell: &mut Shell) { … }
    fn palette_items(&mut self, shell: &Shell) -> Vec<ui::PaletteItem> { … }
    fn run(&mut self, action: &str, shell: &mut Shell) { … }
}
```

`Parts { sidebar, toolbar, inspector, status }` is read once a frame, so a screen turns its toolbar or inspector on and off by returning different parts.

| Region | Size | Fill | Hairline | Filled by |
|---|---|---|---|---|
| Title bar | 52 tall, 14 at the sides | `titlebar` | below | NCF: mesh mark, name, crumb, search trigger, `title_extras`, window buttons |
| Sidebar | 232 wide, padding 14 / 12, full height below the title | `side_bg` | right | `sidebar`; NCF adds the footer |
| Toolbar | `TOOLBAR_H` (52): a 32 control plus 10 above and below, 16 at the sides | `toolbar_bg` | below | `toolbar`: left group, right group, 8 apart |
| Stage | the rest | `stage` | none | `ui`, with no padding: pad pages with `LAYOUT_HOME_PAD` |
| Inspector | 300 wide, padding 14, 14 between items | `side_bg` | left | `inspector` |
| Status bar | 38 tall, 16 at the sides, 18 between items | `toolbar_bg` | above | `status_bar` |

- **The inspector hides below 1080 wide.** `shell.inspector_shown()` says whether it is showing this frame, so the app can move its content into the stage.
- **The sidebar footer** belongs to NCF: a hairline, a Settings link (Ctrl/Cmd+,) and, when the `cloud` feature is on and someone is signed in, an account row with their initials, name and plan. Clicking it opens Settings on Account. Signed out, there is no row. When the links don't fit, the top part scrolls and the footer stays.
- **Without a sidebar** the settings gear sits in the title bar.
- Every region is a child `Ui` clipped to its rect, so nothing spills into the next one.

| Part | Rust |
|---|---|
| The screen's main action, full width at the top of the sidebar | `ui::side_primary(ui, label, icon)` |
| Nav link and group label | `ui::side_link(ui, icon, label, count, on)`, `ui::side_section(ui, label)` |
| Status text, 12.5 `text_2` | `ui::status_text(ui, text)`, figures with `ui::stat(ui, "117", "words")` |
| The regions for a window size | `app::regions(screen, parts)` |
| Title bar with the mesh mark, name, crumb and window buttons | `chrome::title_bar_with(ui, ctx, &info, crumb, centre, extras)` |
| Backdrop, outline and resize grips | `chrome::backdrop`, `chrome::window_outline`, `chrome::resize_handles` |
| Splash card | `splash::Splash::new(info).show(ctx)`; `set_status(update_status)` adds the update line; `set_offer(offer)` turns it into the update prompt, and `take_choice()` returns *Update now*, *Download*, *Not now* or *Skip this version* |
| Update prompt without a splash | `splash::prompt(ctx, &info, &offer)`: the same card over a scrim; keys don't reach the app until it is answered |
| Maker line ("LEDGER BY" + the NativeCompute logo) | `ui::maker_line(ui, rect, centred, "Ledger")` |
| NativeCompute logo, tinted | `ui::logo(ui, height, tint)`, clickable: `ui::logo_link(ui, height, tint)` |

**Window buttons** (Windows and Linux) are 32 square at `R_SM` with a hover fill, in the order Minimise, Maximise, Close for both the eye and the Tab key; Close turns `danger` with white. Each has a tooltip. On the Mac the native traffic lights stay.

### Command palette

Ctrl/Cmd+K, or the search trigger in the title bar, opens it. It does not open while a confirmation or the update prompt is up.

- **Items:** the app's `palette_items`, then NCF's own under "App": Open settings, Switch to light/dark, Check for updates (when the app has a repo) and About. `ui::PaletteItem::new(group, label, action).chord(Some(shortcut))` shows the shortcut as a keycap.
- **Matching:** every word you type must appear in the group or the label, in any case. Labels that start with what you typed come first, then labels where every word starts a word, then the rest; ties keep the app's order. `ui::palette_filter(&items, query)` is the same ranking as a list of indices.
- **Keys:** ↑ and ↓ move and wrap, Enter runs, Esc or a click on the scrim closes, Tab stays in the box. Hovering selects and a click runs.
- **Running:** actions starting `ncf-` are NCF's. Anything else goes to `NcfApp::run`, which calls `answer(action, None, shell)` unless you override it.
- **Look:** 620 wide (less on a narrow window), 18% down the window, `menu_bg` at `R_XL` with the lift shadow; 42-tall rows with the group in a 70 column; the pick is `signal_soft` with `signal_hi` text; hints for Move, Open and Close at the foot.

On the web the same jobs are done by `.site-header` (`data-header` hides it on scroll down), `.nav`, `.mobile-nav`, `.site-footer` and `.maker`.

## Icons

![Icons](shots/icons-light.png)

`ncf::icons::show(ui, Icon::Search, 16.0, pal().text)` places an icon. `icons::draw(painter, rect, icon, colour)` paints one into a rect. `Icon::ALL` lists every icon. The gallery's Icons page shows them with their names.

Icons are outlines. The stroke is a tenth of the size (`icons::stroke_width`, 1.8 at 18 px) with round ends, and components draw them at 18 (16 in small controls). Only `Icon::StarFilled` is filled (`icons::FILLED`).

Missing an icon? Add it to `crates/ncf/src/icons.rs` as strokes with `line` or `seg`, add it to `Icon::ALL`, and run the gallery in both casts at 16 and 18 px.

On the web, icons are inline SVG with `stroke="currentColor"` and `stroke-width="1.6"` on a 20 px box.

---

## Marks

![Marks](shots/marks-dark.png)

- `mark::NATIVECOMPUTE.paint(painter, rect)` is the company mark. On the web use `brand/mark.svg`, `brand/logo-dark.svg` (on dark) and `brand/logo.svg` (on light) with the `.on-dark` and `.on-light` classes.
- Each app has its own mark built from slanted strokes. See [`brand.md`](brand.md#app-marks).
- `mark::spinner(painter, centre, radius, anim::clock(ctx), pal().signal_hi)` is the one loading indicator. Call `anim::keep_going(ctx)` while it shows.

---

## Keyboard

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cmd { NewItem, Search }

impl ncf::keys::Command for Cmd { … }

let mut keymap: Keymap<Cmd> = Keymap::default();
for cmd in keys::fired(ctx, &keymap, &Cmd::all(), ncf::WEB) { … }
```

- `keys::settings_ui(ui, &mut keymap, &mut capture, &Cmd::all(), ncf::WEB)` is the whole Settings → Keyboard page: every command, its keys, rebinding and reset.
- `keys::keycap(ui, label, listening, custom)` draws one key: a 6 px rounded cap in mono type, tinted signal while it listens and when the binding is custom.
- Write bindings with `keymap.serialize()` from `NcfApp::write_settings` and read them back with `keymap.parse_line(key, value)` in `read_setting`.
- Shortcut text in tooltips and hints comes from `keymap.label(cmd, ncf::WEB)` or `keys::text(&shortcut)`, after a middle dot: `Search · Ctrl+F`.

---

## Web behaviour (`ncf.js`)

| Hook | Does |
|---|---|
| `data-header` | Gives the header its fill and hairline once the page scrolls. Wires the mobile menu button (`data-menu`). |
| `role="tablist"` | Arrow keys, Home and End, `aria-selected`, `hidden` panels, optional `#hash` sync (`data-hash="off"` to disable). |
| `data-fit` | Fits giant text to its container on load and resize. |
| `data-clock` | A live HH:MM:SS clock. |
| `data-copy="#selector"` or `data-copy-text="…"` | Copies the element's text, or the given text, and confirms with a toast (`data-copied` changes the message). |
| `data-tray`, `data-tray-open`, `data-tray-close` | The slide-over tray, with focus trap and Escape. |
| `data-theme-toggle` | Switches dark and light and remembers it. |
| `input[type=range]` | Paints the filled part of the track. |

`window.NCF` gives `toast(text, action?)`, `confirm({ title, body, yes, no, danger })` (resolves to true or false), `tray.open(id)` and `tray.close(id)`, `setTheme("dark" | "light")`, `fit()` and `reduceMotion`.

---

## Web panel (`ncf-panel.css`)

Admin panels and dashboards (the NativeCloud panel at cloud.nativecompute.net is the first) load `ncf-panel.css` after `ncf.css`. It adds the B2B panel layout and the data components a site doesn't need. `web/panel.html` shows every one of them in a working shell.

| Class | Is |
|---|---|
| `.app` with `.side` and a content column | The shell. The sidebar is fixed at 264 px from 1024 px up; below that it's a drawer opened with `.app[data-nav="open"]`, a `.nav-btn` and a `.side-scrim`. |
| `.side-head`, `.side-nav`, `.side-link`, `.side-label`, `.side-sep`, `.side-foot` | Sidebar parts. The current link takes `aria-current="page"` and gets a signal rule on its left edge. |
| `.switcher` with `.menu-wrap` and `.menu` | The organization switcher: a button with an avatar, a name and a HUD line, opening a menu of `.menu-item`s. `aria-checked="true"` marks the current one; `.menu--up` opens upwards (the user menu). |
| `.topbar`, `.crumbs`, `.topbar-actions`, `.find-btn` | The sticky top bar: breadcrumb in HUD type, and the button that opens the command palette with its keys. |
| `.page`, `.page-head`, `.page-title`, `.page-sub` | A page: display title (at least 28 px), one line under it, one primary action on the right. |
| `.block`, `.block-head`, `.grid-2` | A titled group on a page, and two columns of them from 900 px up. |
| `.stats`, `.stat` | A row of big numbers, each with a HUD label and an optional meter. |
| `.meter` with `.meter-bar` | A usage bar. Set `--k` from 0 to 1; `data-level="warn"` (80 %) and `"full"` (95 %) change its colour. |
| `.avatar` (`--sm`, `--lg`), `.avatars`, `.person` | Initials on a circle tinted by `--hue` (0 to 359), the same colours as the app's `view::avatar`. `.avatars` overlaps a few; `.person` is an avatar with a name and a second line. |
| `.state` (`--ok`, `--signal`, `--warn`, `--danger`) | Status as HUD text after a small square. Never a pill. |
| `.table-wrap`, `.table`, `.sort`, `.pager` | Data tables: sticky HUD header, `aria-sort` on sortable headers, `aria-selected` rows, `.num-col`, `.act` and `.check-col` cells. Add `.table--stack` and `data-label` on each cell to turn rows into stacked cards below 640 px. |
| `.list` | A plain bordered list of rows, for short lists that don't need columns. |
| `.empty` | An empty state: a heading, one sentence and the action that fills it. |
| `.skeleton`, `.skeleton--row` | Loading placeholders. Still under reduced motion. |
| `.palette` (a `<dialog>`), `.palette-input`, `.palette-list`, `.palette-group`, `.palette-item`, `.palette-foot` | The command palette (Ctrl or Cmd with K). The highlighted item takes `aria-selected="true"`. |
| `.auth`, `.auth-top`, `.auth-main`, `.auth-card`, `.auth-foot`, `.or` | Sign-in and sign-up pages: one centred column of 27 rem. |
| `.code-box`, `.otp` | A code to read or copy, in large mono type, and an input for a 6-digit code. |
| `.app-ask` | "Sign in to NativeDraft on Ann's Mac?": the app's mark next to the question. |
| `.kv` | Label and value rows. |
| `.danger-zone` with `.row-action` | Destructive actions, each with a sentence saying what goes. |
| `.script-preview` | A read-only, scrollable view of a script's text. |
