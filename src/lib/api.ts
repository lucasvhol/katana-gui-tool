/**
 * Backend access. In the desktop app every call goes to Rust through the
 * generated bindings. In a plain browser (`npm run dev`) an in-memory stand-in
 * is used so the UI can be developed without a Rust build. It does not render
 * or validate `.kbd` and only simulates the kanata runner.
 */
import { isTauri } from '@tauri-apps/api/core';

import { commands, events } from './bindings';
import type {
  Intent,
  KanataInfo,
  Project,
  RunnerEvent,
  RunnerSnapshot,
  RunnerState,
  SaveOutcome,
  Settings,
  Snapshot,
} from './types';

export interface Backend {
  readonly native: boolean;
  snapshot(): Promise<Snapshot>;
  apply(intent: Intent): Promise<Snapshot>;
  reset(): Promise<Snapshot>;
  save(): Promise<SaveOutcome>;

  runner(): Promise<RunnerSnapshot>;
  start(): Promise<void>;
  stop(): Promise<void>;
  reload(): Promise<void>;
  changeLayer(layer: string): Promise<void>;
  onRunnerEvent(cb: (e: RunnerEvent) => void): Promise<() => void>;

  settings(): Promise<Settings>;
  setSettings(s: Settings): Promise<Settings>;
  detectKanata(path: string | null): Promise<KanataInfo>;
}

/** Turns serialized `CommandError`s (`{kind, detail}`) into readable `Error`s. */
export function toError(e: unknown): Error {
  if (e instanceof Error) return e;
  if (typeof e === 'string') return new Error(e);
  if (typeof e === 'object' && e !== null) {
    const { kind, detail } = e as { kind?: string; detail?: unknown };
    if (typeof detail === 'string') return new Error(detail);
    if (detail && typeof detail === 'object') return toError(detail);
    if (kind) return new Error(kind.replaceAll('-', ' '));
  }
  return new Error(String(e));
}

const wrap =
  <A extends unknown[], R>(f: (...a: A) => Promise<R>) =>
  (...a: A): Promise<R> =>
    f(...a).catch((e: unknown) => Promise.reject(toError(e)));

const nativeBackend: Backend = {
  native: true,
  snapshot: wrap(() => commands.getSnapshot()),
  apply: wrap((intent: Intent) => commands.applyIntent(intent)),
  reset: wrap(() => commands.resetProject()),
  save: wrap(() => commands.saveProject()),
  runner: wrap(() => commands.getRunner()),
  start: wrap(async () => void (await commands.startKanata())),
  stop: wrap(async () => void (await commands.stopKanata())),
  reload: wrap(async () => void (await commands.reloadKanata())),
  changeLayer: wrap(async (layer: string) => void (await commands.changeKanataLayer(layer))),
  onRunnerEvent: (cb) => events.runnerEventMsg.listen((e) => cb(e.payload)),
  settings: wrap(() => commands.getSettings()),
  setSettings: wrap((s: Settings) => commands.setSettings(s)),
  detectKanata: (path) => commands.detectKanata(path),
};

// ---- browser preview ---------------------------------------------------------

function starter(): Project {
  return {
    layouts: ['ansi_tkl', 'mouse_5btn'],
    defcfg: [['process-unmapped-keys', 'yes']],
    src: ['caps', 'a', 's', 'd', 'f', 'mbck', 'mfwd'],
    aliases: { back: { kind: 'key', name: 'mbck', mods: [] } },
    layers: [
      {
        name: 'base',
        color: null,
        map: {
          caps: {
            kind: 'tap-hold',
            tap: { kind: 'key', name: 'esc', mods: [] },
            hold: { kind: 'layer-while-held', layer: 'nav' },
            tapMs: 200,
            holdMs: 200,
          },
          mbck: { kind: 'alias', name: 'back' },
        },
      },
      {
        name: 'nav',
        color: '#4f8cff',
        map: {
          s: { kind: 'key', name: 'left', mods: [] },
          d: { kind: 'key', name: 'down', mods: [] },
          f: { kind: 'key', name: 'right', mods: [] },
          mfwd: { kind: 'key', name: 'tab', mods: ['ctrl'] },
        },
      },
    ],
  };
}

const DEFAULT_SETTINGS: Settings = {
  kanataPath: null,
  mode: 'child-process',
  port: 4039,
  extraArgs: [],
  startOnLaunch: true,
  launchAtLogin: false,
  closeToTray: true,
  followActiveLayer: true,
};

function previewBackend(): Backend {
  let project = starter();
  let settings = { ...DEFAULT_SETTINGS };
  let runner: RunnerState = {
    mode: 'child-process',
    status: { state: 'stopped', reason: null },
    tcpConnected: false,
    activeLayer: null,
    layerNames: [],
  };
  const listeners = new Set<(e: RunnerEvent) => void>();
  const emit = (e: RunnerEvent) => listeners.forEach((l) => l(e));
  const setRunner = (patch: Partial<RunnerState>) => {
    runner = { ...runner, ...patch };
    emit({ kind: 'state', state: runner });
  };
  const log = (text: string) =>
    emit({ kind: 'log', line: { tsMs: Date.now(), stream: 'studio', text: `[preview] ${text}` } });

  const snap = (): Snapshot => ({
    project: structuredClone(project),
    kbd: ';; Browser preview: .kbd rendering and validation run in the Rust core.\n;; Start the desktop app with `npm run tauri dev`.\n',
    problem: null,
  });
  const layer = (name: string) => {
    const l = project.layers.find((x) => x.name === name);
    if (!l) throw new Error(`unknown layer \`${name}\``);
    return l;
  };

  return {
    native: false,
    snapshot: async () => snap(),
    reset: async () => ((project = starter()), snap()),
    save: async () => {
      throw new Error('Saving needs the desktop app');
    },
    apply: async (intent) => {
      const prev = project;
      project = structuredClone(project);
      try {
        switch (intent.kind) {
          case 'set-action': {
            const l = layer(intent.layer);
            if (!intent.action || intent.action.kind === 'transparent') delete l.map[intent.key];
            else {
              l.map[intent.key] = intent.action as Project['layers'][number]['map'][string];
              if (!project.src.includes(intent.key)) project.src.push(intent.key);
            }
            break;
          }
          case 'add-layer':
            if (project.layers.some((l) => l.name === intent.name))
              throw new Error(`layer \`${intent.name}\` already exists`);
            project.layers.push({ name: intent.name, color: intent.color ?? null, map: {} });
            break;
          case 'remove-layer':
            if (project.layers[0]?.name === intent.name) throw new Error('the first layer cannot be removed');
            project.layers = project.layers.filter((l) => l.name !== intent.name);
            break;
          case 'rename-layer':
            layer(intent.from).name = intent.to;
            break;
          case 'set-layer-color':
            layer(intent.name).color = intent.color ?? null;
            break;
        }
      } catch (e) {
        project = prev;
        throw e;
      }
      return snap();
    },

    runner: async () => ({ state: runner, logs: [] }),
    start: async () => {
      setRunner({ status: { state: 'starting' } });
      log('starting simulated kanata');
      await new Promise((r) => setTimeout(r, 400));
      const names = project.layers.map((l) => l.name);
      setRunner({
        status: { state: 'running', pid: 4242 },
        tcpConnected: true,
        layerNames: names,
        activeLayer: names[0] ?? null,
      });
      log('connected');
    },
    stop: async () => {
      setRunner({ status: { state: 'stopped', reason: null }, tcpConnected: false, activeLayer: null });
      log('stopped');
    },
    reload: async () => log('reloaded'),
    changeLayer: async (l) => setRunner({ activeLayer: l }),
    onRunnerEvent: async (cb) => {
      listeners.add(cb);
      return () => listeners.delete(cb);
    },
    settings: async () => ({ ...settings }),
    setSettings: async (s) => ((settings = { ...s }), { ...settings }),
    detectKanata: async () => ({ path: null, version: null, error: 'detection needs the desktop app' }),
  };
}

export const backend: Backend = isTauri() ? nativeBackend : previewBackend();
