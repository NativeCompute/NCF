# Working with NCF

NCF is the NativeCompute Framework. It holds the NativeCompute look and the plumbing every NativeCompute app shares. If you are an agent building or changing a NativeCompute app or site, this file is the contract. Read it before you write code, and read it again before you hand work back.

## What to read, in order

1. This file.
2. [`docs/design-language.md`](docs/design-language.md): what the brand looks like and why. On the `ncf-mesh` branch that is Mesh & Grain, from [`docs/reference/MESH-DESIGN-BRIEF.md`](docs/reference/MESH-DESIGN-BRIEF.md).
3. [`docs/components.md`](docs/components.md): every component, its Rust call, its HTML class, and when to use it.
4. [`docs/app-anatomy.md`](docs/app-anatomy.md): how a desktop app is put together on `ncf::app`.
5. [`docs/recipes.md`](docs/recipes.md): screens we have already solved. Copy these before inventing anything.
6. [`docs/writing.md`](docs/writing.md): how NativeCompute talks.
7. [`docs/motion.md`](docs/motion.md) and [`docs/brand.md`](docs/brand.md) when your work touches either.
8. [`docs/cloud.md`](docs/cloud.md) when the app signs in to NativeCloud.

New app? Follow [`.claude/skills/ncf-app/SKILL.md`](.claude/skills/ncf-app/SKILL.md) from step one.

## The rules

### Tokens only
- Every colour comes from `pal()` in Rust or a `var(--…)` in CSS. Never write a hex value, `Color32::from_rgb` or `rgb()` in app code.
- Every size comes from `theme::T_*`, `tokens::TYPE_*`, `tokens::SPACE_*`, `tokens::LAYOUT_*`, the radius scale (`theme::R_XS`, `R_SM`, `R_MD`, `R_LG`, `R_XL`, `R_PILL`) or the CSS `--s-*`, `--t-*` and `--r-*` variables.
- Every shadow comes from `theme::Lift` (`Rest`, `Float`, `Lift`) or the CSS `--shadow*` variables.
- Every duration comes from `tokens::MOTION_*` or `anim::HOVER` in Rust, `--m-*` in CSS.
- A value that is missing from the tokens goes into `tokens/ncf.toml`, then `cargo run -p ncf-tokens`, in an NCF change. It never goes into the app.

### Components before custom drawing
- Use `ncf::ui` and `ncf::theme` first. Look in [`docs/components.md`](docs/components.md) and the gallery (`cargo run -p ncf-gallery`) before drawing anything by hand.
- When you have to draw by hand, build from `theme::surface`, `theme::tile`, `theme::mesh`, `theme::hover_surface`, `theme::type_galley` and the tokens, so the result reads as ours.
- Let `ncf::app` draw the window shell. Fill its regions through `NcfApp::parts`, `sidebar`, `toolbar`, `inspector`, `status_bar` and `palette_items`; `ui` is the stage.
- On the web, use the class names in `web/ncf.css` as they are. Do not restyle `.btn`, `.panel` or `.tabs` per page.

### Do
- Mesh & Grain: monochrome controls, flat surfaces with 1px `line` hairlines, wide bold type, and colour only in the mesh.
- One accent, and it is ink: `signal` is near-black in light and near-white in dark. It fills the primary button, the switch when on, and the caret. Text on it is `ink`.
- Colour appears only through NCF's mesh: `theme::mesh` (hero, covers, the app mark, empty states), `theme::gradient_bar` and `theme::marker`. Nothing interactive is coloured except danger and the violet focus ring.
- Tiles, cards, rows and sections are flat `panel` surfaces with a `line` border and no shadow. Shadows from `theme::Lift` go only under things that float: menus, popovers, toasts, dialogs and the palette.
- Selection is a soft fill (`pal().selected()`, `nav_on`, `seg_on`), not an inversion.
- Corners from the scale: 8 for nav, menu and palette items, 10 for buttons and inputs, 12 for the segmented control, menus, rows and cards, 18 for tiles, lanes and sections, 22 for dialogs, pills for chips, switches, progress and avatars.
- Display type (titles, the hero greeting, big numbers) is Mona Sans wide 112% at 700 with tight tracking, 24 px and up. Headings are the 108% wide cut at 700. UI and body text are the normal width: 600 for buttons and labels, 500 for menus, 400 for running text. Use the `tokens::TYPE_*` rows through `theme::font_type`.
- Eyebrows and sidebar group labels are the only capitals in the interface. Keycaps are Mona Sans 500 at 11 px; there is no mono face.
- Sentence case for buttons, labels and body copy. Verbs first on buttons. One primary button per screen.
- Every interactive element has a focus ring: 2 px `focus` (violet), offset 2 px, following the element's corners. Every icon-only button has a tooltip with its name and shortcut.
- Hit targets are at least 28 px in the desktop app and 44 px on the web.
- Every text and background pair meets WCAG AA. `cargo test -p ncf-tokens` checks the palette, including text on soft washes, tags, avatars and the hero mesh; you check your own pairs.
- Say state in words: "Saved", "Synced to your cloud". Never with a coloured dot.
- Respect the Animations switch (desktop) and `prefers-reduced-motion` (web). Motion is 100 to 200 ms ease-out.
- The appearance follows the computer by default (`Appearance::System`), with Light and Dark as choices. Never special-case one cast in an app.
- Long text is measured and shortened with `ui::elide_to_width`, never cut by character count.
- On this branch the web side (`web/ncf.css`) keeps the v0.5.1 look. Do not mix the two in one product.

### Never
- Real blur, frosted glass, or any gradient other than NCF's mesh. Do not build gradients yourself.
- Colour on controls, links or selection. Colour on anything except the mesh, danger and the focus ring.
- A shadow under a tile, card or row.
- Status-dot badges ("● Live", "● Synced") or pills on static text. A chip is for a tag a person can act on.
- Corners off the radius scale.
- Emoji in the interface.
- Motion longer than 300 ms, except what NCF already does (the splash). Bouncy, elastic or overshooting motion anywhere. Animating the mesh.
- Made-up people, content, metrics or testimonials, custom cursors, cartoon illustration.
- A system fallback font. Mona Sans ships in the binary.
- Text set in the display cut below 24 px (use the heading cut instead).

### Code
- No comments in source code. If a marker helps you find your place later, use a lazy one: `// thing part here` or `// function_name here---`. Explanations go in `docs/`.
- Keep `cargo test` and `cargo clippy --all-targets -- -D warnings` clean on Linux and on `x86_64-pc-windows-gnu`. CI runs both on GitHub's Macs too (Apple Silicon and Intel), and nothing merges until they pass there.
- Anything that differs by platform takes an `Os` (`ncf::Os`) instead of reading `cfg!` in place, so tests on Linux can run the macOS and Windows branches. On a Mac the window keeps the native frame (`chrome::viewport`), shortcuts are shown with `keys::label` ("Cmd", "Option"; never `keys::text`, which is for files), and Option with a letter or number is never a default shortcut because it types a character.
- The template under `templates/app` must build, test and pass clippy straight from `ncf new`. CI checks it.
- Generated files (`crates/ncf/src/tokens.rs`, `web/ncf-tokens.css`) are never edited by hand.

### People's data
- Never delete, rewrite or move a person's files as a side effect. Write with `platform::write_atomic`. Ask with `shell.ask` before anything destructive.
- Settings live in `platform::app_folder(name)/settings.conf`. Keep old keys readable when you rename one.
- When an app is moved onto a new NCF version, its saved files must open exactly as before. Checksum them before and after.

## Checking your work

```sh
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy --workspace --all-targets --all-features --target x86_64-pc-windows-gnu -- -D warnings
cargo build -p ncf --lib --target wasm32-unknown-unknown
cargo run -p ncf-tokens -- --check
tools/shots.sh
```

`tools/shots.sh` writes every gallery screen in both casts to `docs/shots/`. Compare your screens with them side by side. If yours look different, yours are wrong.

The gallery's Mesh page mirrors the concept's Components view. `tools/compare.sh ours.png ref.png out.png [--ours-crop WxH+X+Y] [--ref-crop WxH+X+Y] [--blur R]` puts a shot next to a reference PNG from `docs/reference/` with a difference image, so you can check spacing, radii, weights and colours against the concept.
