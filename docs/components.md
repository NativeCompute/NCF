# Components

Every component NCF ships, for the desktop (`ncf` crate) and the web (`web/ncf.css` and `web/ncf.js`). Each entry gives the Rust call, the HTML, and when to use it.

The screenshots come from the desktop gallery (`cargo run -p ncf-gallery`, or `tools/shots.sh` to write them all). The web gallery is `web/gallery.html`: open it in a browser.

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
| Tag | `ui::tag(ui, "Night", Some(1))`, `ui::live_tag(ui, "Live")` | `.tag`, `.tag--night` | A short state on an item: time of day, draft, revision colour, someone in it now. | Actions (use a chip button). |
| Link | `ui::link(ui, "nativecompute.net")` | `<a class="link">` | Leaving the app or going to another page. | Actions inside the app (use a button). |

Long text inside a fixed width goes through `ui::elide_to_width(ctx, text, font, tracking, width)`. It measures the real glyphs and cuts at a word with an ellipsis. Never cut by character count.

---

## Buttons

![Controls](shots/controls-dark.png)

| Component | Rust | HTML | Use when |
|---|---|---|---|
| Primary | `ui::button(ui, "New item", Some(Icon::Plus), true)` | `<button class="btn btn--primary">` | The one action the screen exists for. |
| Ghost | `ui::button(ui, "Export", Some(Icon::Download), false)` | `<button class="btn btn--ghost">` | Every other action. |
| Quiet | `ui::quiet_button(ui, "Skip", None)` | `<button class="btn btn--quiet">` | Tertiary actions, skip, show more. |
| Danger | `shell.ask(title, body, "Delete", true, "delete")` | `<button class="btn btn--danger">` inside `.confirm` | Only as the answer to a confirmation. |
| Small | `ui::button_sized(ui, label, icon, accent, Some(w))` for a fixed width | `.btn--sm`, `.btn--block` | Toolbars, headers, a full-width footer button. |
| Icon button | `ui::icon_button(ui, Icon::Search, "Search · Ctrl+F", 28.0)` | `<button class="icon-btn" aria-label="…">` with a `.tip` | A frequent action with a well-known icon. Always give the tooltip, with the shortcut after a middle dot. |
| Ribbon button | `ui::ribbon_button(ui, Icon::Bold, "Bold", "Bold · Ctrl+B", on)` | n/a | A toggle in an editing toolbar. |

`ui::button_response` returns the `egui::Response` when you need hover or position. Buttons are pills; on hover the primary darkens to `signal-deep` and the ghost takes a `panel-2` fill. Do not add a second hover effect.

---

## Chips

| Component | Rust | HTML | Use when |
|---|---|---|---|
| Chip | `ui::chip(ui, "Shared", Some(pal().group(2)))` | `.card-flag` | A tag on an item, in its group colour. |
| Chip button | `ui::chip_button(ui, "+ Tag")` | n/a | Adding a tag. |

A chip is never decoration on static text. If nothing can be done with it, write it as a label or a tag instead.

---

## Inputs

| Component | Rust | HTML | Use when |
|---|---|---|---|
| Field | `ui::field(ui, &mut self.name, "Name", 240.0)` | `<div class="field"><label>…</label><input class="input"><p class="hint">…</p></div>` | One line of text. Put the shortcut in the hint: `Search · Ctrl+F`. |
| Field with an error | n/a | `data-invalid="true"` on `.field`, `<p class="error">` | A web form value fails validation. Say what is wrong and how to fix it. |
| Select | `ui::dropdown` with a menu (below) | `<select class="select">` | One choice from a list. |
| Text area | `egui::TextEdit::multiline` styled by `theme::apply` | `<textarea class="textarea">` | Several lines. |
| Toggle | `ui::toggle(ui, &mut on)` | `<span class="switch"><input type="checkbox"><span></span></span>` | On or off, applied at once. |
| Toggle row | `ui::toggle_row(ui, "Compact cards", "One line per item.", &mut on)` | `<label class="check">` | A setting, with a label and one line of detail. |
| Slider | `ui::slider(ui, &mut v, 0.0..=1.0)` | `<input type="range">` (filled by `ncf.js`) | A value on a continuous scale. Show the value in the label. |
| Segmented | `ui::segmented(ui, &[("Grid", Icon::Grid), ("List", Icon::List)], i)` | `.tabs` | Two to four views of the same thing. |
| Tabs | `ui::tabs(ui, &["Dark", "Light"], i)` | `<div class="tabs" role="tablist">` with `.tab` buttons | Switching panels. On the web `ncf.js` wires arrow keys, `aria-selected` and `hidden`. |
| Vertical tabs | `ui::vertical_tabs(ui, &[("Appearance", Icon::Palette), …], i)` | n/a | The left rail of a settings window or a gallery. |
| Swatch | `ui::swatch(ui, colour, "Blue", selected, None)` | n/a | Picking a group colour. |

---

## Menus and popovers

```rust
let resp = ui::dropdown(ui, Icon::List, &self.sort, self.open, 200.0);
if resp.clicked() {
    self.open = !self.open;
    self.opened_on = shell.frame_no;
}
if self.open {
    let mut rects = vec![resp.rect];
    egui::Area::new(egui::Id::new("sort-menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(resp.rect.left_bottom() + egui::vec2(0.0, 4.0))
        .show(ui.ctx(), |ui| {
            ui::popover_frame().show(ui, |ui| {
                ui.set_width(192.0);
                if ui::menu_item(ui, &mut rects, "Newest first", Icon::History, false) { … }
                if ui::menu_item(ui, &mut rects, "Clear all", Icon::Trash, true) { … }
            });
        });
    if (ui::Dismisser { opened_on: self.opened_on }).should_close(ui.ctx(), shell.frame_no, &rects) {
        self.open = false;
    }
}
```

- `ui::menu_width(ui, &labels)` sizes a menu to its longest label.
- `ui::menu_item_enabled` greys out an item that cannot run now. Keep it visible so people learn it exists.
- A critical item (`true`) turns red on hover. Put it last, after a gap.

---

## Surfaces

![Surfaces](shots/surfaces-dark.png)

| Component | Rust | HTML | Use when |
|---|---|---|---|
| Panel | `theme::panel_box().show(ui, \|ui\| …)` or `theme::panel(painter, rect)` | `<div class="panel panel-pad">` | Grouping related content. |
| Bracketed panel | n/a | `.panel.bracket` | A featured panel on a marketing page. |
| Card | `theme::surface(painter, rect, theme::R_LG, Lift::Rest)` | `<article class="card">`, `.card--chosen` | An item in a grid a person can open. |
| Tile | `theme::tile(painter, rect, theme::R_XL, i)` with `ui::big_number` | `.tile--coral`, `--lilac`, `--sun`, `--sky` | The few facts a screen exists to show. Ink text only. |
| Floating bar | `ui::pill_bar(ui, \|ui\| ..)` | the site header | Tools that float above the content. |
| Sidebar link | `ui::side_link(ui, Icon::Home, "Home", Some("3"), on)`, `ui::side_section(ui, "Cloud")` | `.side-link` | Places in a glass sidebar. The current one is an inverted pill. |
| Search trigger | `ui::search_trigger(ui, 380.0, "Search or jump to…", "Ctrl+K")` | `.find-btn` | The title bar's way into the command palette. |
| Segmented tabs | `ui::seg_tabs(ui, &tabs, current, Some(width))` with `SegTab { label, icon, count, dot }` | `.seg` | Switching views or panels. Given a width, the tabs share it and shrink to fit. |
| Stat chip | `ui::stat_chip(ui, "117", "words")` | `.stat-chip` | A figure in a status pill. |
| Select button | `ui::select_button(ui, "Element", "Action")` | `.select` | A dropdown whose current value matters more than its name. |
| Empty state | `ui::empty_state(ui, Icon::File, title, body, Some("New script"))` | `.empty` | A list or screen with nothing in it yet. Say what will appear and offer the one action. |
| Section label | `ui::section(ui, "Where things live")` | `<p class="hud">01 / Section</p>` in `.section-head` | Grouping rows in settings or a long page. |
| Separator | `ui::separator(ui)` | `<hr>` or a hairline border | Between groups of rows. |
| Spec list | n/a | `<dl class="spec">`, `<dl class="facts">` | Pairs of label and value. |
| FAQ | n/a | `<div class="faq"><details>…</details></div>` | Questions and answers. |
| Focus ring | `theme::focus_ring(painter, rect)` | automatic on `:focus-visible` | Any control you draw yourself that takes keyboard focus. |
| Scrim | `ui::scrim(ctx, id, t)` | `.tray-scrim` | Behind a modal window. |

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

Notices are pills: a lifted surface with a dot of their tone colour, a label in that colour (Done, Note, Warning, Error) and the message. They stack at the bottom centre and leave on their own. Confirmations are a rounded surface in the centre over a scrim, with a tone dot and eyebrow, the title, the body, and a primary and a ghost button (the primary is the danger pill for anything that deletes); they wait for an answer.

| Component | Rust | Web | Use when |
|---|---|---|---|
| Info | `shell.say(title, body)` | `NCF.toast("Saved.")` | Something happened that a person might want to know. |
| Done | `shell.ok(title, body)` | `NCF.toast("Exported.", { label: "Open", run })` | An action finished. Offer the next step if there is one. |
| Warning | `shell.warn(title, body)` | `NCF.toast(…)` | Something failed. Say what and what to do. |
| Confirm | `shell.ask(title, body, yes, danger, action)`, then handle `action` in `NcfApp::answer` | `await NCF.confirm({ title, body, yes, danger })` | Before anything that cannot be undone. |
| Tray | n/a | `<div class="tray-root" data-tray>`, opened by `data-tray-open="id"` or `NCF.tray.open(id)` | A slide-over panel for detail or a form on the web. |
| Banner | n/a | `<div class="banner">` | One persistent line at the top of a form. |

Outside `ncf::app`, an app can own a `Deck<A>` directly and call `deck.show(ctx)` each frame.

---

## Window chrome

Supplied by `ncf::app::run`. You do not call these unless you build your own shell.

| Part | Rust |
|---|---|
| Backdrop and wallpaper | `chrome::backdrop(ctx, pal().void)`, `theme::wallpaper(painter, rect, radius)` |
| Title bar with the app mark, name, extras and window buttons | `chrome::title_bar(ui, ctx, &info, \|ui\| …)` |
| Resize grips for the undecorated window | `chrome::resize_handles(ctx)` |
| Splash card | `splash::Splash::new(info).show(ctx)`; `set_status(update_status)` adds the update line; `set_offer(offer)` turns it into the update prompt, and `take_choice()` returns *Update now*, *Download*, *Not now* or *Skip this version* |
| Update prompt without a splash | `splash::prompt(ctx, &info, &offer)`: the same card over a scrim; keys don't reach the app until it is answered |
| Maker line ("LEDGER BY" + the NativeCompute logo, links to nativecompute.net) | `ui::maker_line(ui, rect, centred, "Ledger")` |
| NativeCompute logo, tinted | `ui::logo(ui, height, tint)`, clickable: `ui::logo_link(ui, height, tint)` |

On the web the same jobs are done by `.site-header` (`data-header` hides it on scroll down), `.nav`, `.mobile-nav`, `.site-footer` and `.maker`.

---

## Icons

![Icons](shots/icons-light.png)

`ncf::icons::show(ui, Icon::Search, 16.0, pal().text)` places an icon. `icons::draw(painter, rect, icon, colour)` paints one into a rect. `Icon::ALL` lists every icon. The gallery's Icons page shows them with their names.

Missing an icon? Add it to `crates/ncf/src/icons.rs` as strokes on the same 1.5 px weight, add it to `Icon::ALL`, and run the gallery in both casts at 13 and 16 px.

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
