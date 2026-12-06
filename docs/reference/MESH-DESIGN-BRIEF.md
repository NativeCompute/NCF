# Design brief: Mesh & Grain, on its own NCF branch

This brief is for the agent building the new NativeCompute app. Read it together with the stack brief (`nativecompute-app-brief.md`). That brief covers how we build apps; this one covers how the new app **looks**.

The look is **Gradient Mesh and Grain**:
- The controls are crisp, quiet and black-and-white: ink on white in light mode, white on near-black in dark.
- Colour appears in only one form: soft, grainy mesh-gradient light. It is kept for the few places that deserve it: the hero, covers, the app mark, empty states, progress bars and the selected marker.

The aim is that the whole app looks like it belongs to the same family as the best developer tools of 2024–2026.

The reference files sit next to this brief:
- `mesh-concept.html`: the original interactive concept, with Home, Write, Cards and Components views and a light/dark toggle. **It is the source of truth for every value below.** Open it in a browser and compare against it side by side.
- `home-*.png`, `write-*.png`, `cards-*.png`, `components-*.png`: screenshots of those four views in light and dark, at 2× scale.

The concept was drawn for a screenwriting app. Copy the **design language**, not the screenplay content. The app's own screens come from its own features.

---

## 0. Where the work happens

1. **Branch NCF from tag `v0.5.1`, never from `main`.**
   - Use the branch name agreed for this app (for example `contentplan-design`).
   - All the Mesh work goes on that branch: tokens, fonts, component and shell changes, gallery, docs and shots.
2. **Never merge the branch into NCF `main`, and never open a PR against `main`,** unless the owner explicitly says so.
   - NativeDraft builds from NCF `main` (locked to `de9dff0` in its `Cargo.lock`). It must keep looking exactly as it does today.
3. **Tag releases on the branch**, for example `v0.5.1-mesh.1`, `v0.5.1-mesh.2`, and so on. Pin the new app to a tag:
   ```toml
   ncf = { git = "https://github.com/NativeCompute/ncf", tag = "v0.5.1-mesh.1" }
   ncf-build = { git = "https://github.com/NativeCompute/ncf", tag = "v0.5.1-mesh.1" }
   ```
   Don't use `branch = ...`.
4. **Copy the reference files into the branch** as `docs/reference/mesh-concept.html` and `docs/reference/*.png`, so the reference travels with the code.
5. **Everything else in NCF's `AGENTS.md` still applies:**
   - tokens only, with nothing hard-coded in the app;
   - components first;
   - no comments;
   - clippy clean on Linux and Windows-gnu;
   - never hand-edit generated files (edit `tokens/ncf.toml` and run `cargo run -p ncf-tokens`).

   This brief replaces only the **look** sections of `docs/design-language.md`. Rewrite that doc on the branch to describe Mesh.

---

## 1. The idea in five rules

1. **Monochrome controls.**
   - Primary actions are ink: `#09090B` with white text in light mode, `#FAFAFA` with ink text in dark mode.
   - Nothing interactive is coloured, except danger (red) and the focus ring (violet).
2. **Colour is light, not paint.**
   - The colour comes from the mesh: four soft radial blobs of coral, violet, blue and pink over a deep base, with fine grain.
   - Use it only in the places listed in §4. If something else wants colour, the answer is no.
3. **Hairlines, not shadows.**
   - Surfaces are flat white (light) or graphite (dark), with a 1px `line` border.
   - Shadows are reserved for things that float: menus, dialogs, toasts and the window itself.
   - Tiles and cards have **no** shadow.
4. **Wide, bold type.**
   - Mona Sans everywhere. Headings and numbers use a **wider cut** (108–115% width) at weight 700, with tight negative tracking.
   - Body text uses the normal width.
5. **Quiet motion.**
   - 100–200ms, ease-out, and nothing bounces.
   - Buttons nudge down 1px when pressed.
   - Respect the Animations switch and reduced-motion settings.

---

## 2. Colour tokens

Write these into `tokens/ncf.toml` on the branch. The names below are the concept's CSS names; **map them onto NCF's existing roles** (shown in the NCF column) wherever a role exists, so `pal()` keeps working. Add new roles only for genuinely new things (the mesh, lanes, avatars, tags).

### Light cast

| Concept token | Value | NCF role / use |
|---|---|---|
| `--bg` | `#F4F4F5` | `void`: the ground behind everything, and the desk behind a page |
| `--surface` | `#FFFFFF` | `panel`: tiles, cards, sections |
| `--surface-2` | `#FFFFFF` | `panel-2`: raised wells, notes, the update box |
| `--sunken` | `#F4F4F5` | `sunken`: segmented-control track, search field, kbd, progress track, number badges |
| `--win-bg` / `--stage-bg` | `#FFFFFF` | main content area (the window body) |
| `--titlebar` / `--side-bg` | `#FAFAFA` | title bar, sidebar, inspector |
| `--toolbar-bg` | `#FFFFFF` | toolbar and status bar |
| `--line` | `#E4E4E7` | `line`: every hairline and tile border |
| `--line-strong` | `#D4D4D8` | `line-strong`: field borders, secondary buttons, menus, dialogs |
| `--win-line` | `#E4E4E7` | window edge |
| `--text` | `#09090B` | `text` |
| `--text-2` | `#52525B` | `text-2` |
| `--text-3` | `#62626A` | `text-3`: eyebrows, captions, counts |
| `--accent` | `#09090B` | `signal`: the primary button fill, switch-on, caret, focus border on fields |
| `--accent-hover` | `#27272A` | `signal-deep` |
| `--on-accent` | `#FAFAFA` | `ink`: text on the accent (in this design the "ink" is light in light mode) |
| `--accent-soft` | `#F4F4F5` | `signal-soft`: selected menu items, palette hover, focus halo |
| `--accent-text` | `#09090B` | `signal-hi`: links and "Open where you left off →" |
| `--hover` | `#F4F4F5` | hover fill for ghost buttons, nav links and rows |
| `--nav-on` / `--nav-on-text` | `#F4F4F5` / `#09090B` | selected nav item; `selected()` no longer inverts |
| `--seg-on` | `#FFFFFF` | the "on" segment |
| `--menu-bg` / `--dialog-bg` | `#FFFFFF` | popovers and dialogs |
| `--field` | `#FFFFFF` | input fill |
| `--switch-off` | `#D4D4D8` | switch track when off |
| `--tooltip` / `--tooltip-text` | `#09090B` / `#F4F4F5` | tooltips |
| `--toast-bg` / `--toast-text` | `#09090B` / `#F4F4F5` | notices (`shell.say`/`ok`/`warn`): inverted |
| `--focus` | `#6E56FF` | `focus`: the focus ring |
| `--scrim` | `rgba(16,18,24,.32)` | modal scrim |
| `--danger` / `--danger-text` / `--danger-soft` | `#D63339` / `#B0222A` / `#FDECEC` | `danger`, `danger-hi`, the danger wash |
| `--ok` / `--ok-text` / `--ok-soft` | `#22985F` / `#1A7148` / `#E3F5EC` | `ok` |
| `--blue-soft` / `--blue-text` | `#E7EFFF` / `#2148B8` | info chip |
| `--night-*` | soft `#EEEBFF`, text `#4C3FC4` | tag hue 1 (violet) |
| `--day-*` | soft `#FFF3D6`, text `#7D5300` | tag hue 2 (amber) |
| `--dawn-*` | soft `#FFE8E1`, text `#A63A1A` | tag hue 3 (coral) |
| `--l1` / `--l2` / `--l3` | `#FF3D8B` / `#6E56FF` / `#FF6A3D` | `groups`: dots for things a person colours (lanes, tags) |
| `--av0..3` | `#6E56FF` `#C93B60` `#1478B0` `#B0541A` | avatar fills, with white initials |
| `--paper` / `--paper-text` / `--paper-text-2` | `#FFFFFF` / `#17181C` / `#5A606C` | a document "page", if the app has one |

### Dark cast

| Concept token | Value |
|---|---|
| `--bg` | `#09090B` |
| `--surface` | `#111113` |
| `--surface-2` | `#18181B` |
| `--sunken` | `#0C0C0E` |
| `--win-bg` / `--stage-bg` / `--titlebar` / `--side-bg` / `--toolbar-bg` | `#09090B` |
| `--line` | `#232327` |
| `--line-strong` | `#34343A` |
| `--win-line` | `#232327` |
| `--text` / `--text-2` / `--text-3` | `#FAFAFA` / `#A1A1AA` / `#8B8B94` |
| `--accent` / `--accent-hover` / `--on-accent` | `#FAFAFA` / `#FFFFFF` / `#09090B` |
| `--accent-soft` | `rgba(255,255,255,.08)` |
| `--accent-text` | `#FAFAFA` |
| `--hover` | `#0C0C0E` |
| `--nav-on` / `--nav-on-text` | `rgba(255,255,255,.08)` / `#FFFFFF` |
| `--seg-on` / `--menu-bg` / `--dialog-bg` | `#18181B` |
| `--field` | `#0C0C0E` |
| `--switch-off` | `#34343A` |
| `--tooltip` / `--tooltip-text` | `#FAFAFA` / `#09090B` |
| `--toast-bg` / `--toast-text` | `#FAFAFA` / `#09090B` |
| `--focus` | `#9D8CFF` |
| `--scrim` | `rgba(0,0,0,.55)` |
| `--danger` / `--danger-text` / `--danger-soft` | `#D9404A` / `#FF9295` / `rgba(229,72,77,.16)` |
| `--ok` / `--ok-text` / `--ok-soft` | `#3DD68C` / `#74E8B4` / `rgba(61,214,140,.14)` |
| `--blue-soft` / `--blue-text` | `rgba(88,150,255,.17)` / `#A4C4FF` |
| `--night-*` | soft `rgba(139,124,255,.18)`, text `#BDB3FF` |
| `--day-*` | soft `rgba(255,196,64,.15)`, text `#FFD57E` |
| `--dawn-*` | soft `rgba(255,120,90,.15)`, text `#FFAB95` |
| `--l1` / `--l2` / `--l3` | `#FF5C9E` / `#9D8CFF` / `#FF8A5C` |
| `--av0..3` | same as light |
| `--paper` / `--paper-text` / `--paper-text-2` | `#111113` / `#FAFAFA` / `#A1A1AA` |

### Mesh colours (a new `[mesh]` token group, per cast)

| Token | Light | Dark | Role |
|---|---|---|---|
| `m0` | `#1B1033` | `#140B26` | deep base under the blobs |
| `m1` | `#FF6A3D` | `#FF5F3D` | coral |
| `m2` | `#A855F7` | `#B23CFF` | violet |
| `m3` | `#2F6BFF` | `#2F6BFF` | blue |
| `m4` | `#FF3D8B` | `#FF3D8B` | pink |

The hero is a **dark** mesh in both casts, so its text is always `#FAFAFA`.

### Contrast checks

Every text pair above must meet WCAG AA in both casts. Extend `ncf-tokens`' contrast tests to cover:
- the new pairs;
- tag text on tag soft fills;
- avatar initials on avatar fills;
- `#FAFAFA` on the hero mesh, sampled under the text area (see §4.1).

If a pair fails, adjust the value on the branch and note the change in the CHANGELOG.

---

## 3. Type

### Fonts

| Role | Face | Notes |
|---|---|---|
| Everything in the UI | **Mona Sans** (by GitHub, SIL OFL) | normal width for body and controls |
| Display, headings, numbers | **Mona Sans, wide**: about 108–115% width, weight 700 | page titles, tile titles, big numbers, section headings |
| Document content | **Courier Prime** (OFL) | only if the app shows a typed "page"; otherwise leave it out |
| Keycaps | Mona Sans 500 at 11px | the concept doesn't use a mono face for kbd |

egui 0.29 can't drive variable-font axes, so **ship static instances**:
- Download the variable Mona Sans from its official GitHub release.
- Cut instances with fontTools: `fonttools varLib.instancer MonaSans[wdth,wght].ttf wdth=100 wght=400 -o MonaSans-Regular.ttf`.
- Make these cuts:
  - normal width at 400, 500, 600 and 700;
  - wide at `wdth=112 wght=700` (display);
  - wide at `wdth=108 wght=700` (headings).
- Put them in `crates/ncf/fonts/` with the OFL text, replacing Bricolage Grotesque and Plus Jakarta Sans **on the branch only**.
- Keep the generated files out of hand edits. Record the exact instancer commands in `docs/brand.md` so the fonts can be rebuilt.

### Type scale

The base is 14px with 1.5 line height. Use tabular figures everywhere.

| Use | Size / line height | Weight | Width | Tracking |
|---|---|---|---|---|
| Hero greeting ("Good evening, Sam") | 46 / 1.1 | 700 | 112% | −0.035em |
| Page title | 34 / 1.1 | 700 | 115% | −0.02em |
| Big number ("1,240", "4 days") | 40 / 1.0 | 700 | 112% | −0.04em |
| Large tile title ("The Long Night") | 24 / 1.2 | 700 | 108% | 0 |
| Dialog title | 18–19 / 1.2 | 700 | 108% | 0 |
| Section heading (Components page) | 17 / 1.2 | 700 | 108% | 0 |
| Tile heading ("Your scripts"), lane heading | 16 / 1.2 (lanes 14) | 700 | 108% | 0 |
| Body | 14 / 1.5 | 400 | 100% | 0 |
| Buttons | 14 (sm 13, lg 15) | 600 | 100% | 0 |
| Menu items, nav links | 13–14 | 500 | 100% | 0 |
| Field labels, segmented controls | 13 | 600 | 100% | 0 |
| Chips | 12 | 600 | 100% | 0 |
| Small / captions | 12 | 400–500 | 100% | 0, `text-3` |
| Eyebrow | 12 / 1.2 | 600, UPPER CASE | 100% | +0.04em, `text-3` |
| Sidebar group label ("CLOUD") | 11 | 600, UPPER CASE | 100% | +0.06em, `text-3` |
| Tags, counts, kbd | 11 | 600 (kbd 500) | 100% | 0 |

**Case rules:**
- Sentence case everywhere.
- Eyebrows and sidebar group labels are the only capitals in the UI.

**NCF mapping:**
- Update `theme::T_*` and the `[font.*]` and `[size.app]` tokens.
- `ui::giant` / `ui::big_number` become the wide 700 cut. Keep the rule that the display style is only used at 24px and up.

---

## 4. The mesh and the grain (the signature)

### 4.1 Hero mesh

The hero is drawn as layers, bottom to top:

1. Base fill `m0`.
2. Four radial blobs. Each is an ellipse sized to the farthest corner, with full colour at its centre fading linearly to transparent at its stop:

   | Blob | Colour | Centre (x%, y% of the tile) | Fades out at |
   |---|---|---|---|
   | 1 | `m4` pink | 2%, 100% | 50% |
   | 2 | `m3` blue | 62%, 92% | 55% |
   | 3 | `m2` violet | 82%, 18% | 50% |
   | 4 | `m1` coral | 18%, 30% | 52% (topmost blob) |

   Paint them in that order, so coral ends up on top.
3. A legibility scrim: a linear gradient from left to right, `rgba(9,9,11,.72)` at 0% → `rgba(9,9,11,.25)` at 55% → transparent at 100%.
4. Grain (see §4.3) at 0.55 opacity, overlay blend.
5. The content on top: eyebrow at 75% white, greeting `#FAFAFA`, body at 86% white.

**Tile size and layout:**
- Radius 18, no border.
- Padding 34px, minimum height 250px.
- Content is vertically centred.

**Buttons on the hero:**
- Primary: `#FAFAFA` fill with ink text.
- Secondary: `rgba(255,255,255,.12)` fill, a `rgba(255,255,255,.35)` 1px border and `#FAFAFA` text.
- The concept puts an 8px backdrop blur behind the secondary button. **Don't**: NCF never uses real blur on desktop. Keep the translucent fill only.

### 4.2 Small mesh fills

**Covers** are 40×52, radius 8, with a white 700 18px initial and grain on top:

| Cover | Layers |
|---|---|
| `cv1` | `m1`-coral at (20%, 20%) → transparent at 60%; violet `#A855F7` at (80%, 80%) → 60%; over base `#2F6BFF` |
| `cv2` | pink `#FF3D8B` at (80%, 10%) → 60%; blue `#2F6BFF` at (10%, 90%) → 60%; over base `#1B1033` |
| `cv3` | mint `#22D3A6` at (30%, 80%) → 60%; blue `#2F6BFF` at (90%, 10%) → 60%; over base `#0B1B33` |

Use a fixed set like this, picked by a stable hash of the item's id, so an item keeps its cover.

**Other mesh fills:**
- **App mark** in the title bar: 22×22, radius 7. Coral at (20%, 20%), blue at (80%, 80%), base violet `#A855F7`, plus grain. Make the app icon (`MARK`, `--emit-icon`) feel like a sibling of this.
- **Progress bar:** 8px tall, pill-shaped, on a `sunken` track. The fill is a linear gradient left to right: `m3 → m2 → m4 → m1`.
- **Selected marker:** the number badge of the selected list row is a 135° gradient `m1 → m2`, with white text. It is 24×24, radius 7, 700 11px.
- **Empty state:**
  - A 1px `line` border, radius 12, padding 26, content centred.
  - Two soft washes: `m2` at 22% alpha in an ellipse 60%×80% centred at (50%, 0%), and `m1` at 18% alpha in an ellipse 40%×60% centred at (90%, 100%). Both fade to transparent at 70%.
  - Grain at 0.35.
  - An icon chip: 46×46, radius 14, `accent-soft` fill, `accent-text` icon.

### 4.3 Grain

The concept uses SVG `feTurbulence` fractal noise: `baseFrequency .85`, `numOctaves 3`, stitched, in a 220px tile. It is mapped to **white** with alpha `1.4·a − 0.35` and blended with **overlay**.

To get the same in egui:
- Generate a **tileable 256×256 noise texture once** at startup. Use a deterministic seed and a fractal value or simplex noise with 3 octaves at roughly that frequency. Store white with alpha `clamp(1.4·n − 0.35)`.
- egui has no overlay blend mode, so **bake the grain on the CPU** into each mesh texture using the overlay formula. Don't layer it at draw time.

### 4.4 Drawing it in egui (performance and correctness)

- Render each mesh surface into a **CPU image** (`egui::ColorImage`) and upload it as a texture. Draw it with a rounded `RectShape` that has `fill_texture_id` and `uv` set. Check in a test shot that rounding clips the texture correctly; if it doesn't, build a rounded `Mesh` with UVs.
- **Cache** the textures, keyed by (kind, size rounded up to 8 logical px, cast, `pixels_per_point`). Regenerate only when a key changes, never every frame.
- Render at physical resolution (`size × pixels_per_point`), so the grain stays crisp on HiDPI screens.
- Do the blending in **linear light**, then convert to sRGB, so the blob edges don't go muddy.
- The pieces live in NCF on the branch as `theme::mesh(painter, rect, radius, MeshKind)`, with kinds `Hero`, `Cover(i)`, `Mark`, `Empty`, plus `theme::gradient_bar` and `theme::grain`. The app calls these and never builds gradients itself.
- **Test it:** render the hero texture headless, sample the pixels under the greeting's text rect, and assert ≥ 4.5:1 contrast against `#FAFAFA`.
- A redraw that only moves the mouse must not regenerate any texture. Assert this through a texture-allocation counter in a test.

---

## 5. Space, shape and depth

### Radii

| Element | Radius |
|---|---|
| Nav items, menu items, palette items | 8 |
| Buttons, inputs, selects | 10 |
| Segmented control | 12 (inner buttons 9) |
| Menus, notes, list rows, cards in lanes, cover-free rows | 12 |
| Tiles, lanes, sections | 18 |
| Dialogs | 22 |
| Window | 20 (this only shows with NCF's own frame; on Mac keep the native frame) |
| Document page | 10 |
| Chips, progress bars, switches, avatars | pill or circle |
| Tags, kbd | 6 |

Replace NCF's radius scale on the branch. One way to name it: `R_XS 8`, `R_SM 10`, `R_MD 12`, `R_LG 18`, `R_XL 22`, `R_PILL`.

### Spacing

The 4/8 grid stays.

| Where | Spacing |
|---|---|
| Home padding | 28 |
| Tile grid gap | 18 |
| Tile padding | 22 (hero 34) |
| Sidebar padding | 14 / 12 |
| Toolbar padding | 10 / 16 |
| Inspector padding | 14 |
| Dialog header and footer padding | 16–14 / 18 |
| Dialog body padding | 20 |
| Settings rows | 14 vertical padding, separated by `line` |

### Shadows

| Token | Light | Dark | Use |
|---|---|---|---|
| `shadow-1` | 0 1 2 `rgba(16,24,40,.05)` | 0 1 2 `rgba(0,0,0,.3)` | rarely; the concept removes it from cards |
| `shadow-2` | 0 10 30 `rgba(16,24,40,.12)` | 0 12 30 `rgba(0,0,0,.45)` | menus, popovers, toasts |
| `shadow-3` | 0 24 70 `rgba(16,24,40,.22)` | 0 24 70 `rgba(0,0,0,.6)` | dialogs and the command palette |
| `shadow-win` | 0 30 80 `rgba(0,0,0,.08)` | 0 30 80 `rgba(0,0,0,.5)` | the window |
| `btn-shadow` | 0 1 2 `rgba(0,0,0,.2)` | a 1px ring of `rgba(255,255,255,.1)` | the primary button |
| `seg-shadow` | 0 1 2 `rgba(16,24,40,.1)` + a 1px ring of `rgba(16,24,40,.04)` | 0 1 2 `rgba(0,0,0,.4)` | the "on" segment |
| `shadow-page` | 0 1 3 `rgba(16,24,40,.07)` + 0 12 32 `rgba(16,24,40,.06)` | 0 1 3 `rgba(0,0,0,.4)` | a document page, which also has a 1px `line` border |

Map these onto `theme::Lift`:
- `Rest` = `shadow-1`;
- `Float` = `shadow-2`;
- `Lift` = `shadow-3`.

Add a separate window shadow token if the shell needs one.

**No glass.** This design has no frosted chrome; every bar is solid with a hairline. On the branch, `theme::glass` should draw a solid `menu-bg` with a `line-strong` border and `shadow-2`, so any shared component that asks for glass still looks right.

**The wallpaper is flat.** The window ground is plain `bg`. Set every `[wallpaper]` wash to alpha 0, or switch the wallpaper off.

---

## 6. The window shell

NativeDraft has floating glass pills over a wallpaper. Mesh replaces that with a classic, **solid, hairline-divided shell**. This means changing the NCF chrome on the branch.

```
┌───────────────────────────── title bar 52px ─────────────────────────────┐
│ [mark] AppName / Crumb      [ 🔍 Search or jump to…        Ctrl K ]   ··· │
├──────────────┬───────────────────────────────────────────────────────────┤
│ sidebar 232  │ toolbar (per screen, optional)                            │
│              ├─────────────────────────────────────────────┬─────────────┤
│ [+ Primary]  │                                             │ inspector   │
│ nav links    │   stage (white / #09090B)                   │ 300px       │
│ GROUP LABEL  │                                             │ (optional)  │
│ nav links    │                                             │             │
│ ──────────── │                                             │             │
│ Settings     ├─────────────────────────────────────────────┴─────────────┤
│ account row  │ status bar 38px (optional)                                │
└──────────────┴───────────────────────────────────────────────────────────┘
```

### Title bar

- 52px tall, `titlebar` fill, a 1px `line` underneath, 14px side padding.
- **Left side:**
  - the app mark (22px mesh square);
  - the app name in wide 700 at 14px;
  - a breadcrumb in `text-3` at 13px, with a `/` separator in `line-strong`.
- **Centre:** the search trigger.
  - Grows up to 380px wide, 34px tall, radius 10.
  - `sunken` fill, `line` border, `text-3` placeholder.
  - Search icon on the left, keycap on the right showing `keys::label` for Ctrl/Cmd+K.
  - On hover the border becomes `line-strong`.
  - It opens the command palette.
- **Right side:** the window controls, which NCF already handles. The Mac keeps its native frame.
- **Leave out** the concept's "● Synced" dot. The owner doesn't want small status-dot mentions like that. If sync state matters, put it in plain words in the status bar or Settings.

### Sidebar

- 232px wide, `side-bg` fill, a 1px `line` on its right, padding 14 / 12.
- **Top:** the screen's primary button, full width, with a 10px gap below it.
- **Nav links:**
  - 38px tall, radius 8, an 18px icon plus a 14px 500 label in `text-2`, with an optional count (11px 600 `text-3`) on the right.
  - Hover: `hover` fill, `text` colour.
  - Selected: `nav-on` fill, `nav-on-text` colour, plus an inset 1px `line` ring.
- **Group labels:** 11px upper case, with margins of 12 / 10 / 4.
- **Footer**, pushed to the bottom: a 1px `line` above it, a Settings link, then the account row (30px avatar, a bold name and a small caption).

### Toolbar

- `toolbar-bg` fill, a 1px `line` underneath, padding 10 / 16.
- Groups of controls with 8px gaps: segmented view switch on the left, actions on the right, and one primary button.

### Inspector

- 300px wide, `side-bg` fill, a 1px `line` on its left, padding 14, 14px gaps.
- At the top, a full-width segmented control switches its panes.

### Status bar

- 38px tall, a 1px `line` above it, 12.5px `text-2` text with **bold** numbers in `text`, 18px gaps.
- Its right-aligned part is for save state in words.

### Responsive

- Below about 1080px of window width, hide the inspector and drop the home grid to two columns.
- The minimum window size stays 880×580, and the sidebar is always shown.

---

## 7. Components

Every component goes in `ncf::ui` on the branch, with a gallery entry and a `docs/components.md` entry. Sizes are in logical px. Unless noted otherwise:
- focus is a 2px `focus` ring with a 2px offset, following the corners;
- pressed is a 1px downward nudge;
- transitions are 150ms.

### Buttons

- Sizes: 38px tall, 16px side padding, 8px icon gap, radius 10, 600 14px.
  - Small: 32px tall, 12px padding, 13px text.
  - Large: 46px tall, 22px padding, 15px text.
- **Primary:** `accent` fill, `on-accent` text, `btn-shadow`. Hover fill is `accent-hover`. **One per screen.**
- **Secondary:** `surface` fill, a `line-strong` 1px border, `text` colour. Hover fill is `hover`.
- **Ghost:** no fill, `text-2`. Hover: `hover` fill and `text` colour.
- **Danger:** `danger` fill with white text; on hover, about 8% brighter. Only used in confirmations.
- **Icon-only:** a 38px square (sm 32), `text-2`. It **must** have a tooltip with its name and shortcut.
- **Disabled:** 45% opacity, no press nudge.
- **Busy:** a 14px spinner (2px ring in `line-strong` with an `accent` top arc, turning in 0.8s) plus a verb ending in "…", like "Saving…".

### Segmented control (view switch)

- Track: 3px padding, 2px gap, radius 12, `sunken` fill, `line` border.
- Segments: 32px tall (sm 28), 14px padding (sm 11), radius 9, 600 13px `text-2`.
- The "on" segment: `seg-on` fill, `text` colour, a 1px `line-strong` ring.
- Full-width variant: the segments share the width equally.
- A count badge can sit inside a segment: 11px 700, `accent` fill, `on-accent` text, pill-shaped.

### Dropdown and menus

- **Trigger:** a secondary small button showing "Key **Value** ⌄", with the key in `text-3` 500.
- **Menu:**
  - At least 230px wide, 6px padding, 2px gap, radius 12, `menu-bg` fill, `line-strong` border, `shadow-2`. It opens 6px below the trigger.
  - Items: 34px tall, 10px padding, radius 8, 500 13px, with a keycap on the right. Hover fill is `hover`; the selected item uses `accent-soft` with `accent-text`.
  - A danger item uses `danger-text`.
  - Separators: a 1px `line` with 4 / 6 margins.
- **Select:** looks like an input, with a small chevron on the right.

### Fields

- Inputs: 38px tall, radius 10, `field` fill, a `line-strong` border, 500 14px text, 12px padding.
- **Focus:** the border becomes `accent`, plus a 3px `accent-soft` halo.
- **Label:** 600 13px `text-2`, 6px above the input.
- **Error:**
  - the border becomes `danger`;
  - a message in `danger-text` 12px sits below the input;
  - the message says how to fix it ("Add the part after @, like sam@studio.com").
- **Search field:** an icon inset 12px from the left (38px text padding) and a keycap inset 10px from the right.
- **Field grid:** auto-fit columns at least 220px wide, 16px gaps.

### Switch

- 44×26, pill-shaped. Off track is `switch-off`; on track is `accent`.
- The knob is 20px, inset 3px, white when off and `on-accent` when on, with a small shadow. It slides in 150ms.
- In a list, it always sits on a settings row with a label (and an optional caption).

### Chips and tags

- **Chip:**
  - 24px tall, 9px padding, pill-shaped, 600 12px.
  - Neutral: a transparent fill, a `line` border and `text-2`.
  - Info: `blue-soft` fill with `blue-text`.
  - Chips **label data a person can act on** (a draft name, a revision colour). Never put a pill on static text.
  - **Don't use the concept's green "● Live" chip with a dot.** The owner doesn't want status-dot badges.
- **Tag:**
  - 20px tall, 7px padding, radius 6, 600 11px.
  - Uses the three hue pairs (violet / amber / coral soft fill with matching text) for categories a person assigns.

### Lists and rows

- **Row:**
  - A grid of [leading visual] [title + caption] [trailing chip or action].
  - 10px padding, 12px gaps, radius 12. Hover fill is `hover`.
  - Shorten the title with `ui::elide_to_width`.
- **Selected row:** `nav-on` fill plus an inset 1px `line` ring. The leading number badge switches to the gradient marker (§4.2).
- **People row:** 30px avatar, a bold name, then a small caption, with 10–12px gaps.

### Tiles (home grid)

- **Tile:** `surface` fill, a 1px `line` border, radius 18, padding 22, 10px internal gap, **no shadow**.
  - A clickable tile gets a `line-strong` border on hover.
  - Inside, top to bottom: eyebrow → big title or big number → muted line → optional progress bar → a link-arrow line ("Open where you left off →", 600, `accent-text`, pushed to the bottom).
- **Tile header:** an h3 on the left and a ghost small button on the right.
- **Home layout:** a 4-column grid with 18px gaps.
  - Row 1: the hero, spanning all 4 columns.
  - Row 2: the featured "continue" tile (2 columns), then two stat tiles.
  - Row 3: the main list (3 columns), then a side tile.
  - Adapt the content to the new app, but keep the rhythm: hero → one focus tile plus two numbers → list plus side.

### Board (lanes and cards)

- **Lanes:** three equal columns, at least 220px each, 16px gaps.
  - Lane header: a 10px group dot plus a 14px wide-700 name, with the count right-aligned.
  - Lane body: 8px padding, radius 18, `lane-bg` fill (`#F4F4F5` light, `#0C0C0E` dark), 10px gaps.
- **Cards:**
  - 14px padding, radius 12, `card-bg` fill, a `line` border, **no shadow**.
  - Inside: a small number (11px 700 `text-3`), a bold title, a 13px `text-2` line and an optional tag.
  - While a card is being dragged, it's drawn at 50% opacity.

### Notes and comments

- A row with a 10px gap and 12px padding, radius 12, `surface-2` fill and a `line` border.
- Inside: an avatar, then a bold name, the text, and a small time or location.

### Dialogs

- **Scrim:** `scrim` colour. **No blur on desktop.**
- **Dialog:**
  - Centred, up to 680px wide (small dialogs 420), radius 22, `dialog-bg` fill, a `line-strong` border, `shadow-3`.
  - Header: 16 / 18 padding, a `line` underneath, a wide-700 18px title, and a close icon button.
  - Body: 20px padding.
  - Footer: 14 / 18 padding, a `line` above it, buttons right-aligned with 10px gaps, primary last.
- **Confirmation** (`shell.ask`):
  - A small dialog: a 44px danger icon chip (radius 14, `danger-soft` fill, `danger-text`), then the question as the title.
  - One sentence about what will be lost.
  - Cancel (ghost), then a danger button that names the thing ("Delete script").
- **Settings:** a 150px left nav (36px items, radius 8, 600 13px; selected uses `nav-on`), with the rows on the right.

### Command palette (Ctrl/Cmd+K)

- A dialog 620px wide, placed 18% from the top.
- **Input row:** 14 / 16 padding with a `line` underneath; borderless 500 16px text.
- **Results list:** 8px padding, up to 330px tall.
  - Items are 42px tall, radius 8, 500 14px, with a 70px small category on the left.
  - Hover and selection use `accent-soft`.
- **Footer:** 12px `text-3` key hints, with a `line` above it.

### Notices (toasts)

- Bottom right, 20px from the edges, stacked with 8px gaps.
- `toast-bg` fill, `toast-text` text, radius 12, `shadow-2`, 500 weight, padding 8 / 8 / 8 / 14.
- They hold an ok icon in `ok` and an optional ghost action.
- **Motion:** in over 200ms ease-out, rising 8px; out over 300ms, fading and dropping 6px.
- Map these onto NCF's `shell.say` / `ok` / `warn`.

### Tooltips

- 8px below the target, `tooltip` fill, `tooltip-text` text, 500 12px, padding 7 / 9, radius 8.
- Text is the action name plus its shortcut ("More · Ctrl .").

### Keycaps

- 500 11px, padding 3 / 6, radius 6, `sunken` fill, `text-2`, a `line` border.
- Always generated with `keys::label`, so the Mac shows ⌘.

### Update box

- `surface-2` fill, a `line` border, radius 12, padding 14.
- The title on the left; the version and progress in small text on the right.
- The gradient progress bar sits underneath.

### Icons

- 18px, line style, 1.8 stroke, round caps and joins, `currentColor`.
- Extend NCF's icon set on the branch to match this weight. Don't mix in filled icons.

---

## 8. Motion

| What | How |
|---|---|
| Hover and colour changes | 150ms ease-out (`MOTION_QUICK`) |
| Press | a 1px downward nudge over 100ms |
| Switch knob | 150ms |
| Toast in / out | 200ms ease-out / 300ms |
| Spinner | 0.8s linear loop, the only looping motion |
| Caret | 1.1s step blink |

- The mesh never animates. No drifting blobs and no shimmer; it is light, not a show.
- Nothing bounces.
- Honour the Animations switch and reduced-motion settings: everything snaps.

---

## 9. Writing in the UI

These are the concept's own examples, and they match `docs/writing.md`:
- **Buttons start with a verb:** "New script", "Import", "Export", "Delete script".
- **Errors say the fix:** "Add the part after @, like sam@studio.com".
- **Empty states:** a title, one line, one button: "No scripts in this space yet" / "Move one here from your library, or start a new one." / "New script".
- **Busy labels end in "…":** "Saving…".
- **Every icon-only button** has a tooltip with its name and shortcut.
- **Case:** sentence case, with capitals only in eyebrows and sidebar group labels.

---

## 10. What *not* to copy from the concept

- The backdrop blur on the hero's secondary button and on the scrim: there is no real blur on desktop.
- "● Synced" in the title bar, the "● Live" chip, and any other status-dot badges.
- The web-only prototype bar above the window, and the theme-cycling button.
- The screenwriting content and fake people (Sam Reyes, Crossfire, …). Use the new app's real content, and never show fake metrics.
- System fallback fonts. Ship Mona Sans in the binary.

---

## 11. Checks before calling the design done

1. **Shots:**
   - `cargo run -p ncf-tokens -- --check` and the gallery shots (`tools/shots.sh`) are regenerated on the branch, in both casts.
   - Put the new app's own `--smoke` shots next to the reference PNGs at matching sizes. Spacing, radii, weights and colours should be indistinguishable at 100% zoom.
2. **Contrast:** the tests pass for every pair in §2, including text on the hero mesh.
3. **Cache:** a mouse-move frame allocates no textures (§4.4).
4. **Window size:**
   - At 880×580, nothing clips, overlaps or scrolls sideways.
   - Below 1080px wide, the inspector hides.
5. **Keyboard:**
   - Tab reaches every control, and the focus ring is visible on every one, in both casts.
   - Ctrl/Cmd+K opens the palette.
   - Escape closes overlays.
6. **NativeDraft is untouched:**
   - NCF `main` has no new commits from this work.
   - NativeDraft's `Cargo.lock` still points at `de9dff0`.
   - Run `cargo build` in NativeDraft and confirm its `--smoke` shots haven't changed.
