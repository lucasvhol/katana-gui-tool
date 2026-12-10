import { describe, expect, it } from 'vitest';

import { codeToName, keyLabel, mouseButtonToName, wheelToName } from './keys';
import { LAYOUTS } from './layout';
import { actionText, summarize } from './summary';
import type { Project } from './types';

const project: Project = {
  layouts: ['ansi_tkl', 'mouse_5btn'],
  defcfg: [],
  src: ['caps', 'a', 'mbck'],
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
    { name: 'nav', color: '#4f8cff', map: { a: { kind: 'key', name: 'left', mods: [] } } },
  ],
};

describe('summarize', () => {
  it('splits tap-hold and tags the target layer', () => {
    expect(summarize(project, 'base', 'caps')).toEqual({
      kind: 'tap-hold',
      inherited: false,
      layer: 'nav',
      main: 'Esc',
      sub: '⇧ nav',
    });
  });

  it('resolves aliases for display', () => {
    expect(summarize(project, 'base', 'mbck').main).toBe('Back');
  });

  it('shows base actions as inherited on upper layers', () => {
    const s = summarize(project, 'nav', 'caps');
    expect(s.inherited).toBe(true);
    expect(s.main).toBe('Esc');
  });

  it('shows own actions on upper layers', () => {
    expect(summarize(project, 'nav', 'a')).toMatchObject({ main: '←', inherited: false });
  });
});

describe('actionText', () => {
  it('orders modifiers consistently', () => {
    expect(actionText({ kind: 'key', name: 'tab', mods: ['shift', 'ctrl'] })).toBe('Ctrl+Shift+Tab');
  });
});

describe('key capture mapping', () => {
  it('maps browser codes to kanata names', () => {
    expect(codeToName('KeyQ')).toBe('q');
    expect(codeToName('Digit7')).toBe('7');
    expect(codeToName('CapsLock')).toBe('caps');
    expect(codeToName('F11')).toBe('f11');
    expect(codeToName('Period')).toBe('.');
  });

  it('maps mouse buttons and wheel', () => {
    expect(mouseButtonToName(3)).toBe('mbck');
    expect(mouseButtonToName(4)).toBe('mfwd');
    expect(wheelToName({ deltaX: 0, deltaY: -120 })).toBe('mwu');
  });

  it('labels function keys and letters', () => {
    expect(keyLabel('f5')).toBe('F5');
    expect(keyLabel('q')).toBe('Q');
  });
});

describe('layouts', () => {
  it('parses the TKL layout with 87 keys and every key captured from a browser is on it', () => {
    const tkl = LAYOUTS.get('ansi_tkl');
    if (tkl?.kind !== 'keyboard') throw new Error('missing layout');
    expect(tkl.keys).toHaveLength(87);
    expect(tkl.width).toBeCloseTo(18.25);
    const names = new Set(tkl.keys.map((k) => k.name));
    for (const code of ['KeyA', 'CapsLock', 'ArrowRight', 'Slash', 'F12', 'Pause']) {
      expect(names.has(codeToName(code) ?? '')).toBe(true);
    }
  });
});
