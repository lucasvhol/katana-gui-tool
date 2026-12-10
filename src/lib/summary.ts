/** Turns actions into short keycap text. Pure, so it is unit-tested. */
import { keyLabel, MOD_ORDER, MOD_SYMBOL } from './keys';
import type { Action, Project } from './types';

export interface KeySummary {
  /** Main text on the keycap. */
  main: string;
  /** Second line (tap-hold hold action). */
  sub?: string;
  kind: Action['kind'] | 'default';
  /** Layer whose colour should tint the key. */
  layer?: string;
  /** True when the action is inherited through `_`. */
  inherited?: boolean;
}

export function actionText(a: Action, project?: Project): string {
  switch (a.kind) {
    case 'key': {
      const mods = [...a.mods].sort((x, y) => MOD_ORDER.indexOf(x) - MOD_ORDER.indexOf(y));
      return mods.map((m) => MOD_SYMBOL[m]).join('') + keyLabel(a.name);
    }
    case 'tap-hold':
      return `${actionText(a.tap, project)} / ${actionText(a.hold, project)}`;
    case 'layer-while-held':
      return `⇧ ${a.layer}`;
    case 'layer-switch':
      return `⇥ ${a.layer}`;
    case 'one-shot':
      return `1× ${actionText(a.action, project)}`;
    case 'macro':
      return `Macro (${a.steps.length})`;
    case 'alias': {
      const target = project?.aliases[a.name];
      return target ? actionText(target, project) : `@${a.name}`;
    }
    case 'transparent':
      return '▽';
    case 'no-op':
      return '✕';
    case 'raw':
      return a.text.length > 14 ? `${a.text.slice(0, 13)}…` : a.text;
  }
}

function layerOf(a: Action): string | undefined {
  if (a.kind === 'layer-while-held' || a.kind === 'layer-switch') return a.layer;
  if (a.kind === 'tap-hold') return layerOf(a.hold) ?? layerOf(a.tap);
  return undefined;
}

/**
 * Summary for `key` on `layerName`. Missing entries on non-base layers are
 * transparent and show what they inherit from the base layer.
 */
export function summarize(project: Project, layerName: string, key: string): KeySummary {
  const layer = project.layers.find((l) => l.name === layerName);
  const base = project.layers[0];
  const own = layer?.map[key];

  const describe = (a: Action, inherited = false): KeySummary => {
    const resolved = a.kind === 'alias' ? (project.aliases[a.name] ?? a) : a;
    const layerRef = layerOf(resolved);
    const common = { kind: resolved.kind, inherited, ...(layerRef ? { layer: layerRef } : {}) };
    if (resolved.kind === 'tap-hold') {
      return {
        ...common,
        main: actionText(resolved.tap, project),
        sub: actionText(resolved.hold, project),
      };
    }
    return { ...common, main: actionText(resolved, project) };
  };

  if (own) return describe(own);
  if (layer && base && layer !== base) {
    const fromBase = base.map[key];
    if (fromBase) return describe(fromBase, true);
    return { main: keyLabel(key), kind: 'default', inherited: true };
  }
  return { main: keyLabel(key), kind: 'default' };
}
