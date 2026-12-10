import { Serial } from '@ijprest/kle-serial';

import ansiTkl from './layouts/ansi_tkl.json';
import extras from './layouts/extras.json';
import mouse5 from './layouts/mouse_5btn.json';

/** A key in layout units (1u = one standard key). */
export interface KeyGeom {
  name: string;
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface KeyboardLayout {
  id: string;
  name: string;
  kind: 'keyboard';
  keys: KeyGeom[];
  width: number;
  height: number;
}

export interface MouseLayout {
  id: string;
  name: string;
  kind: 'mouse';
  buttons: string[];
}

export type Layout = KeyboardLayout | MouseLayout;

interface LayoutFile {
  id: string;
  name: string;
  kind: string;
  kle: unknown;
}

/** Parse a KLE layout whose legends are kanata key names. */
export function parseKeyboard(file: LayoutFile): KeyboardLayout {
  const kb = Serial.deserialize(file.kle as Parameters<typeof Serial.deserialize>[0]);
  const keys: KeyGeom[] = kb.keys.map((k) => ({
    name: (k.labels.find((l) => l) ?? '').trim(),
    x: k.x,
    y: k.y,
    w: k.width,
    h: k.height,
  }));
  return {
    id: file.id,
    name: file.name,
    kind: 'keyboard',
    keys,
    width: Math.max(...keys.map((k) => k.x + k.w)),
    height: Math.max(...keys.map((k) => k.y + k.h)),
  };
}

function load(file: LayoutFile): Layout {
  if (file.kind === 'mouse') {
    return { id: file.id, name: file.name, kind: 'mouse', buttons: file.kle as string[] };
  }
  return parseKeyboard(file);
}

export const LAYOUTS: ReadonlyMap<string, Layout> = new Map(
  [ansiTkl, mouse5].map((f) => {
    const l = load(f as LayoutFile);
    return [l.id, l] as const;
  }),
);

/** Keys not on the keyboard layouts, grouped for the key picker. */
export const EXTRA_KEYS: readonly { group: string; keys: readonly string[] }[] = extras.groups.map(
  (group, i) => ({ group, keys: extras.kle[i] ?? [] }),
);
