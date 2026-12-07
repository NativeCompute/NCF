# Changelog

NCF follows [semantic versioning](https://semver.org). Apps pin a tag, so nothing here reaches an app until it moves to that tag.

## 0.5.1-mesh.1 (2026-12-07, `ncf-mesh` branch only, tag `v0.5.1-mesh.1`)

The Mesh & Grain look, built on the `ncf-mesh` branch from v0.5.1. This branch is never merged into `main`; apps that want it pin a `v0.5.1-mesh.N` tag. The reference is in `docs/reference/`. The crate version stays 0.5.1; only the tag carries the Mesh name. The web side (`web/ncf.css`, the web gallery and the panel) keeps the v0.5.1 look on this branch.

### Tokens

- **Monochrome controls.** `signal` is ink: #09090B in the light cast and #FAFAFA in the dark cast. `ink` is the text that sits on it, so it is light in the light cast. `signal_hi`, the accent as text, is plain `text`. The focus ring is violet (#6E56FF light, #9D8CFF dark).
- **Zinc grounds.** `void` #F4F4F5 / #09090B, `deep` and `panel` #FFFFFF / #111113, `panel_2` #FFFFFF / #18181B, hairlines `line` #E4E4E7 / #232327 and `line_strong` #D4D4D8 / #34343A.
- **A flat window ground.** Every wallpaper wash and the dark-cast glow are clear, and both ends of the base gradient are `void`.
- **New colour roles:**
  - surfaces and chrome: `hover`, `nav_on`, `nav_on_text`, `seg_on`, `menu_bg`, `field`, `titlebar`, `side_bg`, `toolbar_bg`, `stage`, `lane_bg`, `win_line`;
  - controls: `switch_off`, `control_line`;
  - overlays: `tooltip`, `tooltip_text`, `toast_bg`, `toast_text`, `toast_ok`, `scrim`;
  - status: `danger_soft`, `ok_text`, `ok_soft`, `info_soft`, `info_text`;
  - document: `paper`, `paper_text`, `paper_text_2`.
- **New colour lists:** `tag_soft` and `tag_text` (three hues), `avatars` (four, the same in both casts), and `mesh` (`m0`–`m4`: a deep base under coral, violet, blue and pink).
- **Shadows per cast.** `[shadow.light]` and `[shadow.dark]` hold one or two layers each, written `x y blur spread #colour`, for `rest`, `float`, `lift`, `win`, `btn`, `seg` and `page`. Rust gets `Colors::shadows`; CSS gets `--shadow-*` per cast. `SHADOW_REST`, `SHADOW_FLOAT` and `SHADOW_LIFT` are gone; use `theme::shadow_set` or `pal().shadows`.
- **Radii:** `xs` 8, `sm` 10, `md` 12, `lg` 18, `xl` 22, plus pill. New `theme::R_XS` and CSS `--r-xs`.
- **Layout tokens.** A new `[layout]` table (`tokens::LAYOUT_*`, CSS `--l-*`) holds the shell and component sizes from the brief: the title bar 52, the sidebar 232, the inspector 300, the status bar 38, control heights 32/38/46, home padding 28, a grid gap of 18, tile padding 22, and more.
- **Motion:** `hover` is 150 ms. New: `press` 100, `toast_in` 200, `toast_out` 300, and the loop periods `spin` 800 and `blink` 1100.

### Type

- **Mona Sans replaces Bricolage Grotesque, Plus Jakarta Sans and JetBrains Mono.** The desktop ships six static cuts as **NCF Sans** (the licence reserves the name "Mona" for unmodified files): normal width at 400, 500, 600 and 700, wide 112% at 700 for display, and wide 108% at 700 for headings. Figures are tabular in every cut, and the cuts keep their kerning in a `kern` table. The web uses Mona Sans's own variable woff2, unchanged.
- **`tools/fonts.py`** rebuilds the cuts from a `github/mona-sans` checkout (tag `v2.0.27`) and gives the same bytes every time. `docs/brand.md` lists the steps and the axes.
- **The type scale is in the tokens.** New `[type.<use>]` tables for each row of the brief (hero, title, number, tile title, dialog, section, heading, lane, body, buttons, menu, label, chip, caption, eyebrow, group, tag, kbd) give `tokens::TypeStyle` / `tokens::TYPE_*` and CSS `--type-<use>-size`, `-line`, `-weight`, `-width` and `-tracking`.
- **New helpers:** `theme::font_type`, `theme::type_family`, `theme::type_tracking`, `theme::type_text` (upper case for eyebrows and group labels) and `theme::type_galley`. `theme::GROUP_TRACKING` and `theme::group_tracking` for sidebar group labels.
- **Changed values:**
  - `theme::T_*` follow the Mesh scale: title 34 (was 26), heading 16 (17), body 14 (14.5), small 13, label 12, caption 12 (11), micro 11 (10).
  - `DISPLAY_FROM` is 24 (was 26). `DISPLAY_TRACKING` is −0.035 and `HEADING_TRACKING` is 0, read from the tokens. `EYEBROW_TRACKING` is 0.04 (was 0.06). `LABEL_LIFT` is 0.
  - `[font.*]` roles are Mona Sans: display 700 at 112%, heading 700 at 108%, ui 600, body 400, hud 500.
- **Keycaps are Mona Sans 500 at 11.** `keys::keycap` and the shortcut hint in `ui` use `font_med(T_MICRO)`. `FontFamily::Monospace` and `theme::font_mono` now give Mona Sans 500.
- The release gallery binary grew by about 79 KB (10.94 MB to 11.02 MB). The Mona cuts keep about 20,000 kerning pairs each, including Latin Extended-A, which is more than the old faces had.

### Mesh and grain

- **`theme::mesh(painter, rect, radius, MeshKind)`** draws the brief's mesh fills:
  - `Hero`: four blobs over `m0`, the legibility scrim and grain;
  - `Cover(i)`: three fixed covers, picked by `theme::cover_for(id)`;
  - `Mark`;
  - `Empty`: two soft washes on `deep`.
- **Rendering:** each mesh is rendered on the CPU by `theme::mesh_image`, at the display's own resolution, with the grain baked in by the overlay formula.
  - It blends in sRGB, as the browser does, so it matches the concept. This was the owner's choice over the brief's linear-light line.
  - Textures are cached by kind, size (rounded up to 8 px), cast and display scale, and dropped after 300 unused frames.
  - The hero takes about 34 ms at 2× in a release build, and it only re-renders when its key changes.
- **`theme::grain()`** is a fixed, tileable noise tile, matching the concept's `feTurbulence` grain (0.85, three octaves, alpha `1.4n − 0.35`).
- **`theme::gradient_bar(painter, rect, fraction)`** draws a progress bar: a `sunken` pill track with an `m3 → m2 → m4 → m1` fill.
- **`theme::marker(painter, rect)`** draws the selected-row badge, `m1 → m2` at 135°.
- **`theme::write_png`** writes a `ColorImage` to a file. The update art uses it too.
- **New colour lists** `cover_base`, `cover_a`, `cover_b` and `mark`, the same in both casts. CSS gets `--cover-base-N` and the like.
- **`tools/compare.sh`** puts a shot beside a reference crop with a difference image and an RMSE. `ncf-gallery --write-mesh <dir>` writes the mesh fills at 2× for it.
- **Gallery:** the Colour page opens with the hero, covers, the mark, progress bars, the marker and an empty state.
- **Tests:**
  - hero text reads at 4.5:1 or more in both casts: the greeting, the eyebrow at 75% white and the body line at 86% white;
  - moving the mouse makes no texture, and a cast switch back reuses the cached ones;
  - the grain tile is fixed, seamless and as strong as the concept's;
  - rounded meshes put no texture in their corners;
  - `cover_for` is stable and spreads across the three covers;
  - white initials reach 3:1 on every cover.

### Components

Every component follows brief §7, on the phase 1 roles and sizes and the phase 2 type scale. `docs/components.md` gives each one's sizes and colours.

- **Shared states.**
  - The focus ring is 2 px of `focus`, 2 px out, following the corners. It only shows after Tab (`ui::keyboard_mode`), and a pointer press hides it.
  - Pressed controls nudge 1 px down, disabled ones are drawn at 45% (`ui::DISABLED`), and hovers fade over 150 ms.
- **Buttons.** New `ui::Btn` builder:
  - kinds `Primary`, `Secondary`, `Ghost` and `Danger`;
  - sizes `Sm` 32, `Md` 38 and `Lg` 46 (`ui::Size`);
  - `.icon`, `.busy` (a 14 px spinner), `.enabled`, `.tip`, `.width` and `.id`.

  `button`, `button_sized`, `quiet_button` and `button_response` keep their signatures and draw through it. `BUTTON_H` is 38.
- **Icon buttons** are 38 (`ICON_BUTTON`) or 32 (`ICON_BUTTON_SM`) square, and always carry their name as a tooltip. New `icon_button_chord` adds the shortcut.
- **Tooltips.** New `ui::tip(resp, name, chord)` draws NCF's own tooltip, "Name · Ctrl+K", 8 px below. egui's own tooltips are restyled to match.
- **Keycaps.** New `keys::cap`, `keys::cap_text`, `keys::cap_at` and `keys::cap_size`. The shortcut editor's `keycap` takes the same look.
- **Segmented control.** One look for `seg_tabs`, `tabs` and `segmented`: a `sunken` track and a `seg_on` segment with the `seg` shadow, 32 tall. New `seg_tabs_sized` for the 28 px size and `SegTab::new`.
- **Menus.** The popover is solid `menu_bg`. New `ui::MenuItem` builder (`.icon`, `.chord`, `.selected`, `.danger`, `.enabled`) and `ui::menu_separator`. `menu_item` and `menu_item_enabled` are wrappers.
- **Fields.** New `ui::Field` builder (`.label`, `.hint`, `.error`, `.icon`, `.chord`, `.width`, `.id`) with a 3 px halo on focus. Also new: `ui::field_grid` and `ui::select`. `search_field` takes the shortcut.
- **Switch** is 44×26 with a 20 px knob. `toggle_row` makes the whole row clickable.
- **Chips and tags.**
  - Chips are 24 tall: `Chip::Neutral` and `Chip::Info`.
  - Tags are 20 tall in the `tag_soft` / `tag_text` pairs.
  - New `ui::stat(ui, value, unit)` for figures, with no pill.
- **Composite pieces, all new:**

  | Piece | API |
  |---|---|
  | Rows | `ui::Row` (with `Lead` and `Trailing`) |
  | Tiles | `ui::tile`, `tile_header`, `link_arrow` |
  | Boards | `ui::lane` and `ui::Card` |
  | Comments | `ui::Note` |
  | People | `ui::avatar` |
  | Dialogs | `ui::dialog` (with `Dialog` and `DialogOut`) |
  | Progress | `ui::update_box` |
  | Small parts | `ui::icon_chip`, `ui::nav_fill` |

  `empty_state` draws on the Empty mesh with an icon chip and a primary button.
- **Notices.**
  - Toasts sit bottom right with a tone icon, not a dot. They rise in over 200 ms and drop out over 300 ms (`alerts::toast_motion`).
  - `shell.offer` and `Deck::offer` add a toast with one action.
  - Confirmations are a small dialog with an icon chip, and the answer is a danger button when the ask deletes.
  - **Enter no longer confirms a danger ask**; Esc still cancels (`alerts::enter_confirms`).
- **Settings window:** a solid dialog with a header line, a 150 px nav and switch rows.
- **Updater and splash:** the button rows fit 38 px buttons, and progress uses `theme::gradient_bar`.
- **Icons.**
  - The stroke is a tenth of the size (1.8 at 18 px) with round ends (`icons::STROKE`, `icons::stroke_width`).
  - `File`, `Folder`, `FolderOpen` and `FolderPlus` are outlines.
  - New `Icon::Clock`.
  - Only `StarFilled` is filled (`icons::FILLED`).
- **Glass is solid.** `theme::glass` and `glass_frame` draw `menu_bg` with a `line_strong` border. `glass_highlight` draws nothing. `theme::tile` ignores its index and draws the plain tile.
- **New theme helpers:** `theme::luminance`, `theme::over_ground` and `theme::contrast`.
- **Removed or changed** (apps on this branch must update):
  - `ui::live_tag`: removed, with no status dots;
  - `ui::stat_chip`: use `ui::stat`;
  - `SegTab.dot`: removed;
  - `alerts::danger_button`: use `Btn::danger`;
  - `tag_at` and `tag_size`: lost their dot argument;
  - `ui::button_colors`: takes a `Kind` and a hover amount, not a bool;
  - `ui::chip`: takes a `Chip`, not an optional colour;
  - `ui::search_field`: takes an optional shortcut.
- **Gallery:**
  - the Controls page is rewritten;
  - the Surfaces page shows rows, tiles, a board, a note, the update box, a dialog and the empty state;
  - the Notices page has an offer toast.
- **Tests:**
  - each control is the size the brief gives it, and hit targets are 28 or more;
  - the focus ring is the control grown by 3 with its radius plus 3;
  - every colour pair the components draw reads at 4.5:1 for text and 3:1 for icons and borders, in both casts;
  - icons stroke at 1.8 at 18 px and only the full star is filled;
  - the toast motion;
  - Enter never confirms a danger ask, and Esc always cancels;
  - tags, segments and toasts paint no status dots.

### Shell

- **NCF lays out the window.** New optional `NcfApp` methods `parts`, `crumb`, `sidebar`, `toolbar`, `inspector`, `status_bar`, `palette_items` and `run` fill a 52 title bar, a 232 sidebar, a toolbar, a 300 inspector (hidden below 1080 wide) and a 38 status bar, each on its own fill with 1px hairlines between. `ui` is now the stage, with no padding; the old 14px inset is gone, so pad pages with `LAYOUT_HOME_PAD`. The app template does.
- **The sidebar footer** is NCF's: a Settings link and, when signed in to the cloud, an account row (initials, name, plan) that opens Settings on Account. Signed out there is no row. Without a sidebar the settings gear stays in the title bar.
- **Command palette** on Ctrl/Cmd+K or the title search trigger: `ui::palette`, `ui::PaletteItem`, `ui::PaletteState`, `ui::palette_filter`. NCF adds Open settings, Switch to light/dark, Check for updates and About; other actions go to `NcfApp::run`, which falls back to `answer`.
- **Title bar:** `chrome::TITLE_H` is 52 (was 44) and the side inset is 14 (was 2). A 22 mark, the name in the wide 700 cut at 14, and the crumb at 13 in `text_3` after a `/`. Window buttons are 32 squares at `R_SM` with tooltips, not circles; Close fills `danger`. The centre slot keeps clear of the name and crumb.
- **New:** `ui::side_primary`, `ui::status_text`, `app::regions`, `app::Parts`, `app::Regions`, `app::TOOLBAR_H`, `chrome::window_outline`, `Shell::open_palette`, `Shell::open_palette_with`, `Shell::palette_open`, `Shell::inspector_shown`.
- **Keyboard:** the window's drag area and resize grips are no longer Tab stops, so Tab goes straight from the search trigger to the window buttons and the sidebar.
- **Updater:** step markers are icons: a check for done steps, the spinner for the current one, a warning for the one that failed, and nothing for steps not reached.
- **Gallery:** uses the shell. Sections are in the sidebar, the cast switch is in the toolbar, "On this page" in the inspector jumps to a block, and the status bar counts sections, blocks and icons. New flags `--size WxH` and `--palette "query"`.
- **Tests:** region sizes at 1320×900, the inspector hiding at 1000 wide, no gaps or overlaps at 880×580; palette ranking; Ctrl+K, typing, ↓ ↓ Enter and Esc, and no palette during a confirmation; the sidebar footer signed out; Tab reaching the search trigger, the sidebar links and Settings with a ring; shell colour pairs at 4.5:1 in both casts; no dots in the updater.

### Docs and gallery

- **Gallery Mesh page.** The gallery's first page mirrors the concept's Components view block for block, with neutral wording: buttons, switching views, dropdown and select, fields, toggles and choices, feedback (a real toast, confirmation, palette and Settings, and the update box), the empty state, and palette and type. `--section mesh`. The sidebar groups are now Concept, Basics and More, and "On this page" marks the last block when the page is scrolled to the end.
- **Docs rewritten for Mesh:** `design-language.md` (the five rules, colour roles per cast, the mesh, type, space and shape, the shell, components, motion, what not to do), `AGENTS.md` (Do and Never), `motion.md` (150 ms hover, the press nudge, toast timings, no overshoot), plus `brand.md`, `app-anatomy.md`, `recipes.md` and the README.
- **Shots:** `docs/shots` regenerated for all ten gallery pages in both casts, including the new `mesh-*.png`. The `web-*.png` shots are unchanged.
- **Title bar:** the mark is the 22 px mesh square at radius 7 (`theme::mesh(.., MeshKind::Mark)`, new tokens `layout.mark` and `layout.mark_radius`), as the brief asks; the app's own mark still makes its window and taskbar icon. The window buttons are laid out and reached by Tab in the order Minimise, Maximise, Close (`chrome::WINDOW_GAP`).
- **Sidebar:** the line above the footer stops at the side padding, as in the concept.
- **Motion:** `anim::HOVER` is `tokens::MOTION_HOVER` (150 ms) instead of a hand-written 240 ms.
- **Sample text:** the email field on the Controls page uses a neutral `you@` sample, like the Mesh page.

### Contrast changes from the reference

Each was moved to the nearest value that passes.

- Dark `danger` #D9404A becomes #D83C46: white on it was 4.39:1 and is now 4.51:1.
- Light coral lane colour #FF6A3D becomes #E8552A, so the lane bar reads at 3:1 on `lane_bg`.
- The danger button's hover goes 10% deeper, not 8% lighter: white on the lighter red was 4.06:1 in the dark cast.
- New `control_line` and `switch_off` (#8D8D91 light, #64646A dark) give field outlines and the switch track 3:1 against their ground. The concept's #D4D4D8 / #34343A measured about 1.5:1. Tile and card hairlines keep the concept's soft `line`.
- New `toast_ok`: the ok icon on a notice uses the other cast's green, because the notice is inverted. The dark cast's #3DD68C on a white notice measured 1.80:1.

### Palette helpers

- `Pal::selected()` is `(nav_on, nav_on_text)`, a soft fill that no longer inverts. `Pal::hover_fill()` is `hover`.
- `Pal::tag`, `Pal::scrim` and `Pal::pill` read tokens instead of inline values. New `Pal::tag_pair`, `Pal::avatar` and `Pal::mesh`.
- `theme::glass` draws a solid `menu_bg` with a `line_strong` edge and the float shadow, with no highlight. `theme::surface` and `surface_frame` draw the 1px `line` border in both casts.
- `ui::toggle` uses `switch_off` for the off track, and the knob turns to `ink` when on, so it shows on the light track of the dark cast.

### Tests

- The token tests check every text role on every ground, text on soft washes composited over the grounds, white on every avatar, notices and tooltips, the focus ring and control outlines at 3:1, lane colours at 3:1, a flat wallpaper, and the hero text on the mesh base.
- Tests that pinned the v0.5.1 look now pin Mesh:
  - coral as the accent becomes ink as the accent;
  - the warm wallpaper corner becomes a flat ground;
  - the old hex values in the palette and sign-in page tests become the Mesh values.
- Font tests run over the six NCF Sans cuts: Latin coverage and kerning, tabular figures in every cut, the wide cuts wider than the normal cut, the display cut only from 24 px, and every `TYPE_*` row against the brief, with eyebrows and group labels the only upper-case styles.

## 0.5.1 (2026-11-19)

### Window corners

- **No more dark corners.** On Windows and Linux the window is no longer see-through with painted rounded corners: where the system could not show a see-through window, the corners came out as dark squares. `chrome::viewport` now asks for a solid window, `chrome::clear_color` returns the solid fill on every system, and `chrome::window_radius` is always 0.
- **Rounded by Windows 11.** New `chrome::system_corners(frame)` asks Windows 11 to round and shadow the window like any other app. It does nothing on Windows 10, Linux, the Mac and the web. NCF's own runner and the updater window call it; apps with their own `eframe::App` call it at the top of `update`.

## 0.5.0 (2026-11-18)

### Update art

- **A designed update screen.** When a newer release is found, `update::spawn_with` also fetches `https://nativecompute.net/updates/<app>/<version>.json` (`update::art_url`). The manifest holds a title, body, a PNG image, an accent colour and a link, and the update prompt shows it above its buttons, with *Read more* for the link. Breaking: `update::Release` has a new `art` field, and `splash::Offer` gains `art` and `managed`; build offers with `Offer::new(version, can_update)`. `splash::Choice::Open(url)` asks the app to open the link.
- **Careful by design.** Manifests and images only come over https from nativecompute.net, including after a redirect. A manifest may be at most 32 KB and an image at most 2 MB and 2048 px on a side, and the image must be a PNG. Text is trimmed to 80 and 420 characters. The check waits 3 seconds. Anything wrong and the plain prompt shows, as before. Pass a folder to `spawn_with` and the art is kept there for the next launch.
- **Package-manager copies.** `Offer::managed(true)` tells people to update with their package manager, and the primary button opens the release notes.

### Bento 2.0

- **A new look.** Rounded tiles on a soft wallpaper, one coral accent (`signal` is now #FF6A3D), colour tiles in coral, lilac, sun and sky with ink text, soft token shadows, and frosted floating bars (`ui::pill_bar`, `theme::glass`). The dark cast is graphite with a coral glow in the top-left corner.
- **New type.** Bricolage Grotesque for display and headings, Plus Jakarta Sans for the interface. Display type is sentence case. The desktop fonts carry their kerning in a `kern` table so egui sets them properly.
- **Renaming an app.** Breaking: `AppInfo` has a new field, `formerly`, listing the names an app had before. Apps that were never renamed pass `&[]`. A renamed app:
  - keeps using its old data folder until a folder under the new name exists (`AppInfo::folder`), so settings, the device id and NativeCloud sign-in stay put;
  - reads a keychain sign-in saved under the old app id and copies it to the new one;
  - still updates an install that carries the old program name (`updater::Install::detect`, `updater::tidy_app`).
  Nothing is copied or moved on disk.
- **Labels you can read.** `ui::hud` and `theme::font_hud` are now a Plus Jakarta Sans label cut (weight 560, tabular figures baked in) in sentence case with no tracking, instead of upper-case JetBrains Mono. Eyebrows (`ui::eyebrow`) are the only capitals left. Mono is for keycaps and code. Every built-in string (notices, the updater, splash, cloud screens) is sentence case.
- **Glass chrome.** `chrome::title_bar_with` takes a crumb and a centre slot (`TITLE_H` is 44). New widgets for a glass shell: `side_link`, `side_section`, `search_trigger`, `seg_tabs` (shares the width it is given), `stat_chip`, `select_button`, `tag`/`live_tag`, `empty_state`. `theme::glass_highlight` draws the inset edge, `Pal::pill` and `Pal::tag` give their fills, and `Icon::Note` joins the set.
- **The wallpaper** gains a 135° base gradient (`wall_from`, `wall_to`) under its three washes. Translucent tokens are premultiplied the way CSS composites them, and `theme::css_rgba` does the same at runtime, so dark glass stays dark.
- **Tokens.** New colours (`focus`, `on_danger`, `on_tile`, `glass`, `glass_line`, `shadow`, `shadow_soft`, `wall_a/b/c`, `glow`), six `brights`, a radius scale (`RADIUS_SM` to `RADIUS_PILL`; `RADIUS` is now 12), shadows and the wallpaper. The CSS gains `--wallpaper`, `--shadow*`, `--r-*` and website aliases (`--bg`, `--accent`, `--link`, `--on-accent`).
- **System appearance.** `Look.appearance` is `System`, `Light` or `Dark`, saved as `appearance`; `light_mode` is still read and written for older builds. System follows the computer, falling back to dark when it says nothing. On the web the theme toggle cycles auto, light and dark.
- **App icons on the Bento tile.** Breaking: `AppMark` is now built with `AppMark::drawn(name, parts)` or `AppMark::raster(name, png)`. Every app icon sits on the ink tile with the coral glow, and the app binary composes every size (`png`, `ico`, padded `icns`, `svg`). `paint` draws the whole icon; `paint_glyph` draws a drawn mark alone.
- **Components.** Pill buttons with ink text on coral, inverted selection, round toggles and sliders, rounded menus and popovers, pill notices, rounded splash, updater and settings windows, and avatars on the tile colours.
- The browser sign-in page and the web layer use the same tokens.

NativeCloud: accounts, sync and teams for every NativeCompute app.

### Desktop (`ncf`)
- `ncf::cloud`, behind the new `cloud` feature, connects an app to NativeCloud. See [docs/cloud.md](docs/cloud.md).
  - **Settings tabs:** `Shell::enable_cloud` adds **Account** and **Teams** tabs. People sign up with a 6-digit emailed code, sign in, reset a password, edit their profile, see plan meters, manage computers, change email or password, sign out here or everywhere, export everything and delete the account. Teams can be created, renamed and deleted, with email invites, roles, removals, hand-over and leaving.
  - **Client:** `Client` makes typed calls that match NativeCloud's API. Sessions are kept in the system keychain (or a private file on Linux) and refresh themselves. Errors come back as `CloudError`, with wording for people.
  - **Engine:** `Engine` works in the background:
    - an offline outbox that survives restarts;
    - edit-lock renewal;
    - the change feed;
    - when someone else's version wins, yours is kept as a snapshot.
  - **Sync my settings** carries appearance, and the keys an app lists in `NcfApp::synced_settings`, between computers.
  - **Testing:** with `testing`, `cloud::fake::FakeCloud` is an in-memory NativeCloud for tests, and `fake::demo` builds a populated account.
- `Icon::Cloud`.
- The gallery has a **Cloud** page. `--cloud signin|signup|code|account|teams|settings|settings-teams` opens one screen on its own.

## 0.4.0

Launch polish: apps ask about a new version before they open, the splash and updater are shorter, and notices are square readouts.

### Desktop (`ncf`)
- **Update prompt at launch.** The splash waits for the update check, and when a newer version is out, it turns into a prompt with *Update now*, *Not now* and *Skip this version*. The app opens only after a choice. With the splash off, the same card covers the app until it is answered. `splash::Offer`, `splash::Choice`, `Splash::set_offer`, `Splash::take_choice` and `splash::prompt`. A skipped version is stored as `skipped_update`; the settings file is unchanged until one is.
- **Compact splash and updater.** The splash card is 540×200 instead of 540×296, and the updater window 540×308 instead of 540×364; the updater grows only when an error needs the room.
- **Notices in the NCF look.** Notices and confirmations are square panels with a hairline and a tone bar, a HUD label (DONE, NOTE, WARNING, ERROR) and the message. Confirmations use the standard primary and ghost buttons. No more pills or gradient washes.

## 0.3.0

macOS. Every check runs on GitHub's Macs, Apple Silicon and Intel, as well as on Linux and Windows.

### Desktop (`ncf`)
- `ncf::Os` names the platform, so code that differs by platform can be tested for every one of them on any machine.
- The window keeps the native macOS frame: traffic lights, edge resizing, full screen and tiling. The title bar leaves them room and draws no window buttons of its own there, and the custom resize grips are off. `chrome::viewport`, `chrome::fit` (caps the window to the screen, leaving the menu bar and Dock clear) and `chrome::window_radius` hold the rules.
- On a Mac the splash card shows inside the main window, and the window opens centred.
- `keys::label` shows shortcuts the way each platform names its keys: "Cmd+Shift+F" and "Option" on a Mac. `keys::text`, which writes settings files, is unchanged, so a settings file reads the same everywhere.
- `keys::refused` keeps the shortcuts macOS holds for itself, and Option with a letter or number, out of the keymap. A saved shortcut that's refused falls back to its default.
- `NcfApp::on_exit` runs on quit, including Cmd+Q, and the settings are written then.
- `platform`: the data folder is `~/Library/Application Support/<Name>` on a Mac; `reveal` selects the file in Finder; `pick_file` uses the system open panel; `alert` shows a real dialog on every platform.
- `AppMark::png` and `AppMark::icns` (the Mac icon file, 16 to 1024 px), and `bundle::info_plist` for the app bundle.
- On a Mac, apps draw with Metal, and fall back to OpenGL if Metal can't start (`app::renderers`).
- The NativeCompute logo replaces the name in plain type: the maker line, splash, Settings → About and the updater. Clicking it opens nativecompute.net. `ui::logo`, `ui::logo_link`, `ui::menu_logo_item` and `mark::logo`.
- The splash's and updater's progress bars sit directly under their title.
- `ncf::updater`: one-click updates on macOS, Linux and Windows. `Shell::update_now` (or `updater::start`) hands the update to a copy of the app's own program and quits. That copy opens a small window in the NCF look, waits for the app to close, downloads the new release and checks its checksum, installs it the platform's way, copies the library aside first, and reopens the app. If anything fails, nothing is changed and the old version is still installed. Settings → About offers *Update now* when the copy was installed the standard way.
- The mark draws much faster, with the same pixels.

### Tools
- `ncf mark --icns`, and `--emit-icns` / `--emit-info-plist` in new apps.
- New apps call `ncf::updater::from_args` first in `main`, and their release workflow writes a `.sha256` next to every download, so the updater can check what it fetched.
- New apps ship on the Mac: `packaging/macos/bundle.sh` builds one signed, universal app (Apple Silicon and Intel, macOS 11 and newer) and zips it; `install-macos.sh` is the one-line Terminal install, with updates, `--uninstall` and `--from-source`; `install.sh` hands over to it on a Mac; the release workflow attaches the Mac zip, its checksum and the installer.

## 0.2.0

### Desktop (`ncf`)
- The splash card shows how the update check is going, right-aligned above the progress bar: "Checking for updates…", "Up to date", "V2.2.0 is out" or "Could not check for updates". Nothing shows when checks are off. It never holds the splash open.
- `Splash::set_status` and `splash::status_line` for apps that run their own splash. `ncf::app` passes the shell's update status in by itself.
- `update::releases_latest(repo)` gives the link to the newest release page, for a "Download" button.

## 0.1.0

The first release: the NativeCompute look and app plumbing, lifted out of Blackline (now NativeDraft) and nativecompute.net into one framework.

### Tokens
- `tokens/ncf.toml` holds every colour (dark and light), type role and size, spacing step, shape value and motion duration.
- `ncf-tokens` generates `crates/ncf/src/tokens.rs` and `web/ncf-tokens.css`, and checks WCAG AA contrast for every text colour on every surface.

### Desktop (`ncf`)
- Theme: palettes, fonts (Anybody and JetBrains Mono), colour helpers, surfaces, focus ring.
- Components: buttons, icon and ribbon buttons, chips, links, fields, toggles, sliders, segmented controls, tabs, vertical tabs, dropdowns, menus, popovers, swatches, sections, separators, panels, cards, giant and HUD type, and measured text fitting.
- Window chrome: title bar, window buttons, resize grips, backdrop and column guides.
- Splash card, notices and confirmations, the icon set, and the spinner.
- App marks as data, with SVG, PNG and Windows ICO export. The NativeCompute mark.
- `ncf::app`: the shell that runs an app, with Settings (Appearance, the app's tabs, About), saved settings, an update check against GitHub releases, and the maker line.
- Keyboard: commands, rebindable keymaps and the Settings → Keyboard page.
- Platform helpers: data folders, atomic writes, open, reveal and a native file picker on Linux and Windows.
- `ncf::testing::Harness` for headless UI tests.
- Builds for WebAssembly (without `app` and `platform`).

### Web
- `ncf.css`: tokens, fonts, column guides, type roles, buttons, icon buttons and tooltips, header and navigation, panels, cards, tabs, forms, FAQ, tray, toast, confirm, footer, view transitions and reduced motion.
- `ncf.js`: header, tabs, fitted giant text, clock, copy buttons, tray, toast, confirm and the theme switch.
- `gallery.html` with every web component.

### Tools
- `ncf new` writes a complete app: splash, Home, Settings, icons, Windows resources, `install.sh`, CI and release workflows, and docs.
- `ncf-build` embeds the Windows icon and version in `build.rs`.
- `ncf-gallery` shows every desktop component in both casts; `tools/shots.sh` captures them.
- Docs, `AGENTS.md` and the `ncf-app` skill.
