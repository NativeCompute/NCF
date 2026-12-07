# App anatomy

A NativeCompute desktop app is a Rust binary on eframe/egui with NCF doing the shared work. The app draws its own content. NCF draws everything around it, keeps the settings, and checks for updates.

## Start one

```sh
cargo run -p ncf-cli -- new Ledger --tagline "Money, plainly." --repo NativeCompute/ledger
cd ledger
cargo run
```

Or install the CLI once with `cargo install --git https://github.com/NativeCompute/ncf ncf-cli` and run `ncf new Ledger`.

`ncf new` refuses a folder that already has files in it. `--dir` picks the folder; `--ncf-path` points the new app at a local NCF checkout instead of the `v0.2.0` tag.

## What you get

```
ledger/
  Cargo.toml              ncf pinned to a tag; ncf-build for build.rs
  build.rs                embeds the Windows icon and version info
  src/main.rs             MARK, INFO, --emit-icon/--emit-ico/--version, ncf::app::run
  src/app.rs              the app: commands, state, ui, settings tabs, answers
  src/tests.rs            headless tests through ncf::testing::Harness
  packaging/ledger.svg    the app mark
  packaging/ledger.ico    the Windows icon
  packaging/ledger.desktop
  install.sh              Linux install to ~/.local
  .github/workflows/      ci.yml (Linux + Windows, tests, clippy) and release.yml
  README.md, LICENSE, CONTRIBUTING.md, SECURITY.md
```

It runs, passes its tests and passes `cargo clippy --all-targets -- -D warnings` before you change anything.

## The pieces

### `AppInfo`

```rust
pub const INFO: AppInfo = AppInfo {
    name: "Ledger",
    id: "net.nativecompute.Ledger",
    version: env!("CARGO_PKG_VERSION"),
    tagline: "Money, plainly.",
    repo: "NativeCompute/ledger",
    mark: MARK,
    formerly: &[],
};
```

- `name` is shown in the title bar, splash, settings and maker line, and names the data folder.
- `id` is the Wayland app id and the `.desktop` file name.
- `repo` is where the update check looks for releases. Leave it empty to turn the check off.
- `mark` is the app's icon, as data. See [brand.md](brand.md#app-marks).
- `formerly` lists names the app had before, oldest last. After a rename the app keeps using the old data folder when there is no new one, keeps people signed in, and still updates an install that carries the old program name. Nothing is copied or moved.

### `ncf::app::run`

```rust
fn main() -> ncf::eframe::Result<()> {
    ncf::app::run(INFO, |_ctx, shell| app::App::load(shell))
}
```

In order, it:
1. reads `settings.conf` from the app folder;
2. opens an undecorated window with the app mark as its icon (at 128 px, which X11 needs);
3. installs the fonts and applies the cast;
4. calls your closure to build the app, then hands it the settings keys NCF did not use;
5. starts the update check if it is on;
6. shows the splash, then grows the window to 1320 × 900 (minimum 880 × 580).

Every frame it then:
1. follows the computer's light or dark setting when the appearance is System, then draws the flat ground, the window outline and the resize grips;
2. asks `parts` which regions to show and lays them out (see [components § Window shell](components.md#window-shell));
3. draws the title bar: the mesh mark, name, your `crumb`, the search trigger, your `title_extras`, a Settings button when there is no sidebar, and the window buttons;
4. draws the sidebar with your `sidebar` above NCF's footer, then your `toolbar`, your `ui` in the stage, your `inspector` and your `status_bar`;
5. opens Settings on Ctrl+, and the command palette on Ctrl+K, and sends palette picks to your `run`;
6. shows notices and confirmations, and sends answers to your `answer`;
7. saves settings when anything asked for it.

Use `ncf::app::run_with(shell, make)` when you need to change the shell before the window opens, for example to force a cast from a command-line flag.

### `NcfApp`

```rust
impl NcfApp for App {
    fn ui(&mut self, ui: &mut egui::Ui, shell: &mut Shell) { … }
    fn title_extras(&mut self, ui: &mut egui::Ui, shell: &mut Shell) { … }
    fn settings_tabs(&self) -> Vec<(&'static str, Icon)> { vec![("General", Icon::Settings), ("Keyboard", Icon::Keyboard)] }
    fn settings_ui(&mut self, tab: &str, ui: &mut egui::Ui, shell: &mut Shell) { … }
    fn read_setting(&mut self, key: &str, value: &str) { … }
    fn write_settings(&self) -> String { … }
    fn answer(&mut self, action: &str, text: Option<String>, shell: &mut Shell) { … }
    fn about(&mut self, ui: &mut egui::Ui, shell: &mut Shell) { … }
    fn parts(&self, shell: &Shell) -> Parts { … }
    fn crumb(&self) -> Option<String> { … }
    fn sidebar(&mut self, ui: &mut egui::Ui, shell: &mut Shell) { … }
    fn toolbar(&mut self, left: &mut egui::Ui, right: &mut egui::Ui, shell: &mut Shell) { … }
    fn inspector(&mut self, ui: &mut egui::Ui, shell: &mut Shell) { … }
    fn status_bar(&mut self, left: &mut egui::Ui, right: &mut egui::Ui, shell: &mut Shell) { … }
    fn palette_items(&mut self, shell: &Shell) -> Vec<ui::PaletteItem> { … }
    fn run(&mut self, action: &str, shell: &mut Shell) { … }
}
```

Only `ui` is required.

| Method | Called | Do |
|---|---|---|
| `ui` | Every frame | Draw the stage: the space the shell leaves. It has no padding; pad pages with `tokens::LAYOUT_HOME_PAD`. |
| `title_extras` | Every frame, inside the title bar | Up to three icon buttons for global actions. |
| `settings_tabs` | When Settings is open | Your tabs. They sit between Appearance and About. |
| `settings_ui` | When one of your tabs is showing | Draw it with `ui::section`, `ui::toggle_row`, `ui::separator`. Call `shell.save_settings()` after a change. |
| `read_setting` | Once at start, for each key NCF does not own | Parse your values. Ignore keys you do not know. |
| `write_settings` | When settings are saved | Return `key = value` lines. NCF writes its own lines first. |
| `answer` | When a person answers `shell.ask` | Match on the action string you gave. |
| `about` | In Settings → About | Extra lines about the app. NCF already shows the version, tagline, update status and the NativeCompute link. |
| `parts` | Every frame | Which regions to show: `Parts { sidebar, toolbar, inspector, status }`. Default: none, just the stage. |
| `crumb` | Every frame | Text after the app name in the title bar, such as the open document. |
| `sidebar` | When `parts.sidebar` | The top of the sidebar: `ui::side_primary`, then `ui::side_section` and `ui::side_link`. NCF draws the Settings link and account row below it. |
| `toolbar` | When `parts.toolbar` | Left group (a view switch) and right group (actions, one primary). |
| `inspector` | When `parts.inspector` and the window is 1080 or wider | The right panel. Check `shell.inspector_shown()` to move its content when it hides. |
| `status_bar` | When `parts.status` | Left and right groups of `ui::stat` and `ui::status_text`. Say the save state in words. |
| `palette_items` | While the palette is open | Commands for Ctrl/Cmd+K. NCF adds its own under "App". |
| `run` | When someone picks a palette item | Defaults to `answer(action, None, shell)`, so one action switch can serve both. |

### `Shell`

What the app can ask NCF for:

| Call | Does |
|---|---|
| `shell.folder()` | The app's data folder: `$XDG_DATA_HOME/<name in lower case>` or `~/.local/share/<name in lower case>` on Linux, `%APPDATA%\<Name>` on Windows, `~/Library/Application Support/<Name>` on macOS. |
| `shell.say / ok / warn(title, body)` | A notice. |
| `shell.ask(title, body, yes, danger, action)` | A confirmation. The answer arrives in `NcfApp::answer` with `action`. |
| `shell.deck.prompt(title, body, hint, seed, yes, action)` | A confirmation with a text field. The text arrives in `answer` as `Some(text)`. |
| `shell.open_settings(tab)`, `shell.settings_open()` | Open Settings at a tab, or check whether it is open. |
| `shell.open_palette()`, `shell.open_palette_with(query)`, `shell.palette_open()` | Open the command palette, optionally with text already typed, or check whether it is open. |
| `shell.inspector_shown()` | Whether the inspector is on screen this frame. |
| `shell.set_light(bool)` | Change cast. |
| `shell.save_settings()` | Write settings at the end of this frame. |
| `shell.open_url(url)` | Open a link in the browser. |
| `shell.look` | The Appearance settings: `light_mode`, `animations`, `font_scale`, `splash`, `check_updates`. |
| `shell.update` | The update check: `Off`, `Checking`, `Latest`, `Newer(release)`, `Failed`. |
| `shell.frame_no` | A frame counter, for `ui::Dismisser`. |

### Settings file

`settings.conf` in the app folder, one `key = value` per line, written atomically. NCF owns `light_mode`, `animations`, `font_scale`, `splash` and `check_updates`. Everything else is the app's. Never rename a key without reading the old name too.

### Platform helpers (`ncf::platform`)

| Call | Does |
|---|---|
| `platform::app_folder(name)` | The data folder for any app name. |
| `platform::app_folder_or_legacy(name, &["OldName"])` | Uses an old folder if it exists and the new one does not, so a renamed app keeps its data. |
| `platform::write_atomic(path, bytes)` | Writes to a temporary file and renames it over the target. Use it for every save. |
| `platform::open(target)` | Opens a file, folder or URL with the system handler. |
| `platform::reveal(path)` | Shows a file in the file manager. |
| `platform::pick_file(&FileFilter::new(title, label, &["md"]))` | A native open dialog: PowerShell on Windows, kdialog or zenity on Linux, the system open panel on macOS (call it from the UI thread there). |

### Update check (`ncf::update`)

The check fetches `api.github.com/repos/<repo>/releases/latest` once per launch on a background thread, compares versions, and when a newer one is out, asks before the app is used: the splash turns into a prompt with *Update now*, *Not now* and *Skip this version* (or the same card over the app when the splash is off). A skipped version is stored as `skipped_update` and not offered again. Settings → About shows the status, a switch to turn it off, and a link to the release. Publish releases with tags like `v1.2.0`.

## Testing

Enable the `testing` feature in dev-dependencies (the template does) and drive the app headless:

```rust
let mut h = Harness::new(1320.0, 900.0);
let mut shell = Shell::new(INFO);
shell.look.check_updates = false;
let mut app = start(&h.ctx, &mut shell, |_, s| App::load(s));
h.frames(3, |ctx| frame(ctx, &mut app, &mut shell));
h.click(pos, |ctx| frame(ctx, &mut app, &mut shell));
h.press(Key::N, Modifiers::COMMAND, |ctx| frame(ctx, &mut app, &mut shell));
h.type_text("Rent", |ctx| frame(ctx, &mut app, &mut shell));
```

Point `XDG_DATA_HOME` at a temporary folder first so tests never touch real data. The template's `sandbox()` does this.

Draw each screen in both casts in at least one test. Most layout bugs show up as a panic or an overflow in one cast only.

## Updating

When the launch check finds a newer release, `Shell::update_plan()` says whether this copy can update itself: an app in `/Applications` or `~/Applications` on a Mac, `~/.local/bin/<app>` on Linux, or an `.exe` in a writable folder on Windows. A copy run from a source folder can't, and gets a download link instead.

`Shell::update_now(ctx)` (or `updater::start(&plan)` from your own button) copies the running program to a temporary folder as `<app>-updater` and starts it with `--ncf-update`, and then the app quits. Your `main` must call `ncf::updater::from_args` before anything else; the template does. The updater:

1. waits for the app to close;
2. downloads that exact release's files (`releases/download/vX.Y.Z`, never `latest`) and checks them against their `.sha256`;
3. installs them the platform's way:
   - on a Mac, the release's own `install-macos.sh`, run from the downloaded files;
   - on Linux, the tarball's `install.sh`, after checking the new program runs;
   - on Windows, it copies the library aside, moves the old `.exe` aside, and puts the new one in its place;
4. reopens the app.

Every step that can fail comes before the old version is touched. A failure leaves the old version installed and says why, and everything is written to `update.log` in the app's folder. `NCF_UPDATE_SOURCE` points the updater at a local folder of release files for testing, and `--headless` runs it without a window.

## Shipping

See [releasing.md](releasing.md).

## macOS

- **The window.** `chrome::viewport` keeps the native frame on a Mac: the traffic lights, edge resizing, full screen and tiling all come from macOS, with the title bar hidden behind the app's own. `chrome::title_bar` leaves room on the left for the traffic lights and draws no window buttons of its own. `resize_handles` does nothing there. The window is opaque, and macOS rounds its corners.
- **The splash.** On a Mac the splash card shows centred inside the main window, which opens at full size and is capped to the screen (`chrome::fit`), instead of in a small window that then grows.
- **Shortcuts.** `Modifiers::COMMAND` is Cmd on a Mac. Show shortcuts with `keys::label` ("Cmd+Shift+F"). `keys::refused` turns away the shortcuts macOS keeps for itself (Cmd+Q, Cmd+H, Cmd+Tab, Cmd+Space, Cmd+\`, screenshots) and Option with a letter or number, which types a character.
- **Saving on quit.** Cmd+Q ends the app through `NcfApp::on_exit`, not through the close button, so anything unsaved is written there.
- **The app bundle.** `AppMark::icns()` writes the Mac icon file and `bundle::info_plist` the bundle's `Info.plist` (with `NSHighResolutionCapable`, so text is sharp on Retina screens, and macOS 11 as the minimum).
- **Graphics.** On a Mac, `app::run` draws with Metal and falls back to OpenGL if Metal can't start. Don't rely on OpenGL alone there: Apple has deprecated it, and the software OpenGL renderer in macOS 26 hands back empty frames when they are read back.
- **Installing.** `packaging/macos/bundle.sh` (on a Mac) builds `<Name>.app` for both chips, writes its `Info.plist` and icon from the app itself, signs it and zips it. `install-macos.sh` installs that zip from the latest release: it checks the checksum and that the app runs on this Mac before changing anything, waits for the app to be quit, copies the data folder aside first and never deletes it.
