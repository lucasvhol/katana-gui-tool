/**
 * Backend access. In the desktop app every call goes to Rust through the
 * generated bindings. In a plain browser (`npm run dev`) a small in-memory
 * stand-in is used so the UI can be developed without a Rust build; it does
 * not render or validate `.kbd`, which only the Rust core does.
 */
import { isTauri } from '@tauri-apps/api/core';

import { commands } from './bindings';
import type { Intent, Project, Snapshot } from './types';

export interface Backend {
  readonly native: boolean;
  snapshot(): Promise<Snapshot>;
  apply(intent: Intent): Promise<Snapshot>;
  reset(): Promise<Snapshot>;
  save(): Promise<string>;
}

/** Normalises Tauri rejections (serialized `CommandError`) into `Error`. */
function toError(e: unknown): Error {
  if (e instanceof Error) return e;
  if (typeof e === 'object' && e !== null && 'detail' in e) {
    const detail = (e as { detail: unknown }).detail;
    if (typeof detail === 'string') return new Error(detail);
    if (typeof detail === 'object' && detail !== null) {
      const d = detail as { kind?: string; detail?: string };
      return new Error([d.kind, d.detail].filter(Boolean).join(': '));
    }
  }
  return new Error(String(e));
}

const nativeBackend: Backend = {
  native: true,
  snapshot: () => commands.getSnapshot(),
  apply: (intent) => commands.applyIntent(intent).catch((e) => Promise.reject(toError(e))),
  reset: () => commands.resetProject(),
  save: () => commands.saveProject().catch((e) => Promise.reject(toError(e))),
};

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

function previewBackend(): Backend {
  let project = starter();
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
      const next = structuredClone(project);
      const prev = project;
      project = next;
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
  };
}

export const backend: Backend = isTauri() ? nativeBackend : previewBackend();
