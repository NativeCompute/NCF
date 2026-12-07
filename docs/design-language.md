# Design language

On the `ncf-mesh` branch NativeCompute looks like **Mesh & Grain**. Controls are monochrome, surfaces are flat with hairlines, and type is wide and bold. The only colour is a soft, grainy mesh of light, kept for the few places that deserve it. Everything on screen is there to be read or used.

The values on this page come from [`tokens/ncf.toml`](../tokens/ncf.toml). If this page and the file ever disagree, the file is right. The brief this look was built from is [`reference/MESH-DESIGN-BRIEF.md`](reference/MESH-DESIGN-BRIEF.md), and the concept is [`reference/mesh-concept.html`](reference/mesh-concept.html) with its PNGs.

![The Mesh page, light](shots/mesh-light.png)

## Five rules

1. **Monochrome controls.** The primary action is ink: near-black with white text in light, near-white with ink text in dark. Nothing interactive is coloured except danger (red) and the focus ring (violet).
2. **Colour is light, not paint.** Colour comes only from the mesh: soft radial blobs of coral, violet, blue and pink over a deep base, with fine grain. It appears on the hero, covers, the app mark, empty states, progress bars and the selected marker. If anything else wants colour, the answer is no.
3. **Hairlines, not shadows.** Surfaces are flat white (light) or graphite (dark) with a 1px `line` border. Tiles and cards have no shadow. Only things that float have one: menus, dialogs, the palette, toasts and the window.
4. **Wide, bold type.** Mona Sans everywhere. Titles, headings and numbers use the wide cuts at 700 with tight tracking; body text uses the normal width.
5. **Quiet motion.** 100 to 200 ms, ease-out, and nothing bounces. Buttons nudge down 1px when pressed. The Animations switch and reduced-motion settings turn it all off.

## Colour

Two casts, light and dark, share the same role names. Code asks for `pal().panel`, never for a hex value, so every screen works in both.

![Colour, light](shots/colour-light.png)

| Role | Tokens | Light | Dark | Use |
|---|---|---|---|---|
| Ground | `void`, `sunken` | #F4F4F5 | #09090B, #0C0C0E | Behind everything; `sunken` for tracks, the search field, keycaps and number badges. The window ground is flat. |
| Surfaces | `panel`, `panel-2`, `stage`, `menu-bg`, `field` | white | #111113, #18181B | Tiles and sections, raised wells, the window body, popovers and dialogs, inputs. |
| Shell | `titlebar`, `side-bg`, `toolbar-bg` | #FAFAFA, #FAFAFA, white | #09090B | Title bar, sidebar and inspector, toolbar and status bar. |
| Lines | `line`, `line-strong`, `control-line`, `win-line` | #E4E4E7, #D4D4D8 | #232327, #34343A | Every hairline and tile border; field and menu edges; field outlines and the switch track at 3:1; the window edge. |
| Text | `text`, `text-2`, `text-3` | #09090B, #52525B, #62626A | #FAFAFA, #A1A1AA, #8B8B94 | Primary, secondary and tertiary. All three meet AA on every surface. |
| Accent | `signal`, `signal-deep`, `signal-hi`, `signal-soft` | ink | near-white | The primary fill and its hover, accent text and links, the soft wash for selected menu items and the palette pick. |
| On fills | `ink`, `on-danger`, `focus` | | | Text on the accent, text on danger, and the violet focus ring (#6E56FF light, #9D8CFF dark). |
| Selection | `nav-on`, `nav-on-text`, `seg-on`, `hover` | | | A soft fill; selection no longer inverts. `pal().selected()` returns the pair. |
| Status | `ok`, `danger`, `danger-hi`, `danger-soft`, `warn` | | | Results and warnings only, never decoration. |
| Tags | `tag_text`, `tag_soft` | | | Night (violet), Day (amber) and Dawn (coral) tags. `pal().tag(Some(i))`. |
| Groups and avatars | `groups`, `avatars` | | | Lane colour bars, and avatar fills with white initials. |
| Notices and tips | `toast-bg`, `toast-text`, `toast-ok`, `tooltip`, `tooltip-text`, `scrim` | | | Notices and tooltips are inverted: ink in light, near-white in dark. |
| Mesh | `mesh`, `cover_base`, `cover_a`, `cover_b`, `mark` | | | Only for `theme::mesh`. The hero is a dark mesh in both casts, so its text is always #FAFAFA. |

`cargo test -p ncf-tokens` checks every text role on every ground, text on soft washes composited over their grounds, white on every avatar, tag text on tag fills, notices and tooltips, the focus ring and control outlines at 3:1, and the hero text on the mesh, in both casts. The few values moved from the concept to pass are listed in the CHANGELOG.

## The mesh and grain

The mesh is NCF's: apps call it and never build gradients themselves.

| Where | Rust |
|---|---|
| The home hero, 250 tall, text in #FAFAFA | `theme::mesh(painter, rect, R_LG, MeshKind::Hero)` |
| A cover for an item, picked from its id | `theme::mesh(painter, rect, radius, MeshKind::Cover(theme::cover_for(id)))` |
| The app mark in the title bar, 22 square at radius 7 | `MeshKind::Mark`, drawn by the shell |
| The glow behind an empty state | `MeshKind::Empty`, drawn by `ui::empty_state` |
| Progress | `theme::gradient_bar(painter, rect, fraction)` |
| The selected marker | `theme::marker(painter, rect)` |

The mesh never animates. It is rendered once on the CPU at the display's scale, with the grain baked in, and cached by kind, size, cast and scale, so a mouse move allocates no textures.

## Type

One family, Mona Sans, in six static cuts. The desktop ships them inside the binary from `crates/ncf/fonts` as **NCF Sans**, a renamed cut of Mona Sans (see [brand.md](brand.md#fonts)). All are under the SIL Open Font License. Figures are tabular in every cut.

![Type, light](shots/type-light.png)

| Role | Cut | Use |
|---|---|---|
| Display | wide 112%, 700, tracking −0.035em | Page titles, the hero greeting and big numbers, 24 px and up. |
| Heading | wide 108%, 700 | Tile, section, lane and dialog titles. |
| UI | normal, 500 and 600 | Buttons, menus, labels. |
| Body | normal, 400 | Running text. |
| Keycaps | normal, 500 at 11 px | Shortcut keys. There is no mono face in the interface. |

The full scale is `tokens::TYPE_*` (`[type.<use>]` in the tokens): hero 46, number 40, title 34, tile title 24, dialog 18, section 17, heading 16, lane 14, body 14, buttons 13 to 15, menu 13, label 13, chip 12, caption 12, eyebrow 12, group 11, tag 11, kbd 11. `theme::font_type`, `theme::type_tracking` and `theme::type_galley` turn a row into egui type.

Eyebrows (`TYPE_EYEBROW`) and sidebar group labels (`TYPE_GROUP`) are 600 in upper case, in `text-3`. They are the only capitals in the interface.

## Space, shape and depth

- **Spacing** stays on the 4/8 grid: home padding 28, tile gap 18, tile padding 22 (hero 34), sidebar padding 14 / 12, toolbar 10 / 16, inspector 14, dialog body 20.
- **Radii:** `R_XS` 8 (nav, menu and palette items), `R_SM` 10 (buttons and inputs), `R_MD` 12 (segmented control, menus, rows, cards), `R_LG` 18 (tiles, lanes, sections), `R_XL` 22 (dialogs and the palette), `R_PILL` (chips, switches, progress, avatars). Tags and keycaps are 6.
- **Shadows** only under things that float: `Lift::Rest` rarely, `Lift::Float` for menus, popovers and toasts, `Lift::Lift` for dialogs and the palette.
- **No glass.** `theme::glass` draws a solid `menu-bg` with a `line-strong` edge, so older components that ask for glass still look right. There is no real blur anywhere.
- **Focus rings** are 2px `focus`, 2px outside the element, following its corners. A pointer press hides them; the keyboard brings them back.

## The window shell

NCF draws the window: a 52px title bar (mesh mark, name, crumb, search trigger, window buttons), a 232px sidebar with NCF's Settings link and account row at the foot, a toolbar, the stage, a 300px inspector that hides below 1080 wide, and a 38px status bar. Each region has its own fill, with 1px hairlines between. Ctrl/Cmd+K opens the command palette. The app fills the regions through `NcfApp`; see [components § Window shell](components.md#window-shell).

![Surfaces, dark](shots/surfaces-dark.png)

## Components

Every control is in [components.md](components.md) and on the gallery's pages. The ones that carry the look:

- **Buttons** are 38 tall (32 and 46 for small and large) at radius 10, 600 14px. Primary is ink, Secondary is the surface with a `line-strong` edge, Ghost is text with a hover fill, Danger is red. One primary per screen. Disabled is the button at 45%.
- **The segmented control** is the view switch: a `sunken` track with the on segment raised on `seg-on`.
- **Rows, tiles and cards** are flat surfaces with a `line` border. Tiles carry a heading, a line and an arrow link; they hold no colour fill.
- **Tags** are soft fills with coloured text, and lanes use a 3×14 colour bar. There are no status dots anywhere.
- **Notices** are inverted toasts, bottom right, with a tone icon and an optional action.
- **Dialogs** are solid at radius 22 with a header line, a 20px body and the primary button last. Enter never confirms a danger ask; Esc always cancels.

![Controls, light](shots/controls-light.png)

## Motion

| What | How |
|---|---|
| Hover and colour changes | 150 ms ease-out (`MOTION_QUICK`) |
| Press | a 1px downward nudge over 100 ms (`MOTION_PRESS`) |
| Switch knob | 150 ms |
| Toast in and out | 200 ms ease-out, 300 ms |
| Spinner | 0.8 s linear loop, the only looping motion |
| Caret | 1.1 s step blink |

Nothing bounces, and the mesh never moves. More in [motion.md](motion.md).

## Icons and marks

Icons are drawn in code (`ncf::icons`) as outlines with a stroke a tenth of their size and round ends. Only the full star is filled. They take the colour of the text beside them.

The title bar shows the mesh mark. App icons are covered in [`brand.md`](brand.md).

![Icons, dark](shots/icons-dark.png)

## The dark cast

The dark cast swaps every token for its night value: near-black grounds, graphite surfaces with hairlines, a near-white accent with ink text, and the lighter violet focus ring. The mesh and the tags keep their hues. Never special-case a cast in an app: if something looks wrong in one cast, the token is wrong, and the fix goes into `tokens/ncf.toml`.

## What not to do

- Colour anything interactive besides danger and the focus ring.
- Draw a gradient yourself, or put the mesh anywhere not listed above.
- Put a shadow under a tile or card.
- Use status-dot badges ("● Live", "● Synced"). Say it in words.
- Use real blur, or a frosted look.
- Show made-up people, content or metrics.
- Fall back to a system font. Mona Sans ships in the binary.

## The web

The web side (`web/ncf.css`, the web gallery and the panel) keeps the v0.5.1 look on this branch, and the `web-*.png` shots show it. Only the desktop follows Mesh.
