# Kanata Studio

A visual configurator and background runner for [kanata](https://github.com/jtroo/kanata).
It's built with Tauri 2, Rust and Svelte 5, and it validates every change with kanata's own parser.

## Status

Milestones 1 (editor) and 2 (runner and tray) are done.

| Area | State |
| --- | --- |
| Rust core: model, deterministic `.kbd` rendering, edits, validation via `kanata-parser` | done, tested |
| Typed Rust ↔ TS bindings (`tauri-specta`) | done |
| SVG keyboard (KLE layouts) and mouse with side buttons and wheel | done |
| Click-to-assign: keys, modifiers, tap-hold, layers, no-op, raw | done |
| Live key presses and *Press to select* (in-window) | done |
| Light / Dark / System theme, synced with the native title bar | done |
| Save project + atomic write of `studio.generated.kbd` (refused if invalid) | done |
| Runs kanata hidden in the background (no console window), with logs in the app | done |
| Restart with backoff on crashes; no restart after kanata's emergency exit | done |
| Save applies immediately (TCP reload, waits for kanata's confirmation) | done |
| Live active layer from kanata, switch layers from the app or the tray | done |
| Tray icon and menu, close to tray, single instance, open at login | done |
| kanata never outlives the app, even on a crash (Linux, Windows) | done |
| Linux systemd user service mode, attach-only mode for a kanata you start | done |
| macOS launchd mode | planned |
| Global input listener (presses outside the window) | planned |
| Import of existing `.kbd` files, more layouts (ISO, ABNT2) | planned |

## Downloads

Test builds are on the [Releases page](https://github.com/lucasvhol/katana-gui-tool/releases).
To make a new one, open **Actions → Release → Run workflow** and enter a tag such as
`v0.1.0-alpha.2`, or push a tag starting with `v`. GitHub builds installers on Windows,
macOS and Linux and saves them as a draft release, which you publish when you're happy with it.

## Accessibility

Accessibility is checked automatically.

| Area | What is in place |
| --- | --- |
| Keyboard | "Skip to keyboard" link. The keyboard is one Tab stop and the arrow keys move between keys by position. The editor tabs follow the WAI-ARIA tabs pattern. Dialogs and the tour keep focus inside them and return it when closed. |
| Screen readers | Every key reads out its visible label followed by what it does ("Caps Esc ⇧ nav. Tap for Esc, hold for layer nav"). Selections and changes are announced, and every page region and dialog is labelled. |
| Contrast | Every text and indicator colour pair meets WCAG AA in both themes. `src/lib/contrast.test.ts` fails CI if a theme change breaks this. |
| Colour blindness | Layer colours use the Okabe–Ito palette, and colour is never the only cue: changed keys differ in lightness too, and layer names always appear as text. |
| Motion | Respects the OS "reduce motion" setting. |

An axe-core audit of the main screen, tour, key picker and settings, in both themes and in Simple and Advanced mode, reports no violations.

## Requirements

You need Rust (stable, ≥ 1.80) and Node 22+. On Linux you also need the Tauri system packages
(`libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev`).
See <https://v2.tauri.app/start/prerequisites/>.

## Using it

Install kanata from its [releases page](https://github.com/jtroo/kanata/releases)
and put it on `PATH`, or set its path in ⚙ Settings. Use a plain build, not a
`kanata_gui` one, since Kanata Studio provides the tray itself. Kanata Studio
starts kanata with the generated config and `--port 127.0.0.1:4039 --no-wait`.
Every Save (Ctrl+S) validates, writes and reloads.

Three ways to run kanata, chosen in Settings:

| Mode | Behaviour |
| --- | --- |
| Run kanata from this app (default) | Hidden child process. It stops when you quit, and also if the app crashes. |
| systemd user service (Linux) | `~/.config/systemd/user/kanata-studio.service`. It survives quitting and starts at login. |
| Attach | Only connects to the TCP port of a kanata you start yourself. |

## Commands

```bash
npm install
npm run tauri dev        # desktop app with hot reload
npm run dev              # browser-only UI preview (no Rust, no validation)
npm run tauri build      # installers for the current OS

cargo test --workspace   # Rust tests (also regenerates src/lib/bindings.ts)
npm test                 # frontend unit tests
npm run check            # svelte-check, warnings fail
cargo clippy --workspace --all-targets
```

`target/debug/fake-kanata` is a test double that speaks kanata's CLI and TCP
protocol without grabbing any device. Set it as the kanata path to work on the
runner UI on any machine.

`src/lib/bindings.ts` is generated. Run `cargo test -p kanata-studio export_bindings`
after changing any Rust type or command.

## Layout

```
crates/core/          # no GUI deps; all logic, fully unit tested
  src/model.rs        # Project, Layer, Action (Raw = escape hatch)
  src/edit.rs         # Intent + apply(): the only way to mutate a Project
  src/render.rs       # Project -> .kbd (stable, snapshot tested)
  src/validate.rs     # kanata_parser -> Problem { message, line, column }
  tests/              # render/validate snapshots, layout legends are real kanata keys
crates/runner/        # kanata supervisor (actor), TCP client, systemd, orphan guard
  src/bin/fake_kanata.rs  # test double used by the integration tests
src-tauri/            # thin shell: state, commands, settings, tray, storage
src/
  lib/bindings.ts     # generated
  lib/api.ts          # native backend, or in-memory preview in a plain browser
  lib/state.svelte.ts # UI state (runes)
  lib/summary.ts      # action -> keycap text (unit tested)
  lib/layouts/*.json  # KLE layouts; legends are kanata key names
  lib/components/     # Keycap, Keyboard, Mouse, ActionPanel, LayerSidebar, ...
```

## Design rules

1. Kanata stays the engine. This app never handles key events itself; it edits config
   files and runs the official kanata binary as a separate process.
2. Rust owns the truth. The frontend sends `Intent`s and renders the returned `Snapshot`.
3. Kanata never sees an invalid config. Saving is refused while the parser reports a problem.
4. Unknown syntax is preserved through `Action::Raw`.

5. One actor owns the kanata process. Each launch has a generation number, and messages
   from replaced processes are ignored, which rules out restart races.

## Known limitations

On macOS there's no OS mechanism to kill the child if the app crashes. The port guard then
reports the leftover kanata instead of starting a second one. The systemd mode is covered by
unit tests for the unit file, but not exercised end to end in CI. Key-press highlighting only
works while the window is focused; a global listener is planned.

## Adding a layout

Create a layout in <http://www.keyboard-layout-editor.com>, replace each legend with the
kanata key name (`caps`, `bspc`, `lmet`…), and save the raw JSON as
`src/lib/layouts/<id>.json` with `{ "id", "name", "kind": "keyboard", "kle": [...] }`.
`cargo test` checks that every legend is a key kanata knows.

## License

LGPL-3.0-only, matching `kanata-parser`, which is linked into the app.
