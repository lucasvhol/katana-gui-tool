# Kanata Studio

A visual configurator and (soon) supervisor for [kanata](https://github.com/jtroo/kanata).
It's built with Tauri 2, Rust and Svelte 5, and it validates every change with kanata's own parser.

## Status

Milestone 1 (editor foundation) is done.

| Area | State |
| --- | --- |
| Rust core: model, deterministic `.kbd` rendering, edits, validation via `kanata-parser` | done, tested |
| Typed Rust ↔ TS bindings (`tauri-specta`) | done |
| SVG keyboard (KLE layouts) and mouse with side buttons and wheel | done |
| Click-to-assign: keys, modifiers, tap-hold, layers, no-op, raw | done |
| Live key presses and *Press to select* (in-window) | done |
| Light / Dark / System theme, synced with the native title bar | done |
| Save project + atomic write of `studio.generated.kbd` (refused if invalid) | done |
| Runner (hidden kanata process, systemd/launchd), TCP layer sync, tray | next |
| Global input listener (presses outside the window) | planned |
| Import of existing `.kbd` files, more layouts (ISO, ABNT2) | planned |

## Requirements

You need Rust (stable, ≥ 1.80) and Node 22+. On Linux you also need the Tauri system packages
(`libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev`).
See <https://v2.tauri.app/start/prerequisites/>.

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
src-tauri/            # thin shell: state, commands, storage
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
   files and (next milestone) runs the official kanata binary as a separate process.
2. Rust owns the truth. The frontend sends `Intent`s and renders the returned `Snapshot`.
3. Kanata never sees an invalid config. Saving is refused while the parser reports a problem.
4. Unknown syntax is preserved through `Action::Raw`.

## Adding a layout

Create a layout in <http://www.keyboard-layout-editor.com>, replace each legend with the
kanata key name (`caps`, `bspc`, `lmet`…), and save the raw JSON as
`src/lib/layouts/<id>.json` with `{ "id", "name", "kind": "keyboard", "kle": [...] }`.
`cargo test` checks that every legend is a key kanata knows.

## License

LGPL-3.0-only, matching `kanata-parser`, which is linked into the app.
