/**
 * WCAG contrast of the theme tokens in app.css, in both themes.
 * Text pairs need 4.5:1 (AA); large text and UI indicators need 3:1.
 */
import { readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';

type Rgb = [number, number, number];

/** OKLCH (CSS) to linear-light sRGB, clamped to gamut. */
function oklchToLinearSrgb(l: number, c: number, hDeg: number): Rgb {
  const h = (hDeg * Math.PI) / 180;
  const a = c * Math.cos(h);
  const b = c * Math.sin(h);
  const l_ = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m_ = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s_ = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
  const rgb: Rgb = [
    4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
    -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
    -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_,
  ];
  return rgb.map((v) => Math.min(1, Math.max(0, v))) as Rgb;
}

const luminance = ([r, g, b]: Rgb) => 0.2126 * r + 0.7152 * g + 0.0722 * b;

export function contrast(a: Rgb, b: Rgb): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}

function tokens(block: string): Map<string, Rgb> {
  const out = new Map<string, Rgb>();
  for (const m of block.matchAll(/--([\w-]+):\s*oklch\(([\d.]+)%\s+([\d.]+)\s+([\d.]+)\)/g)) {
    out.set(m[1]!, oklchToLinearSrgb(Number(m[2]) / 100, Number(m[3]), Number(m[4])));
  }
  return out;
}

const css = readFileSync(new URL('../app.css', import.meta.url), 'utf8');
const light = tokens(css.slice(css.indexOf(':root {'), css.indexOf(":root[data-theme='dark']")));
const dark = new Map([...light, ...tokens(css.slice(css.indexOf(":root[data-theme='dark']"), css.indexOf('@theme')))]);

/** [foreground, background, minimum ratio] */
const PAIRS: [string, string, number][] = [
  ['fg', 'bg', 4.5],
  ['fg', 'panel', 4.5],
  ['fg', 'panel-2', 4.5],
  ['muted', 'bg', 4.5],
  ['muted', 'panel', 4.5],
  ['muted', 'panel-2', 4.5],
  ['accent', 'panel', 4.5],
  ['accent-fg', 'accent', 4.5],
  ['ok', 'panel', 4.5],
  ['err', 'panel', 4.5],
  ['key-label', 'key-top', 4.5],
  ['key-legend', 'key-top', 4.5],
  ['key-label', 'key-pressed', 4.5],
  ['key-label', 'key-changed', 4.5],
  ['key-legend', 'key-changed', 4.5],
  ['border-strong', 'panel', 3],
  ['key-selected', 'key-top', 3],
];

describe.each([
  ['light', light],
  ['dark', dark],
])('%s theme contrast', (_name, t) => {
  it.each(PAIRS)('%s on %s ≥ %s:1', (fg, bg, min) => {
    const a = t.get(fg);
    const b = t.get(bg);
    expect(a, `missing --${fg}`).toBeDefined();
    expect(b, `missing --${bg}`).toBeDefined();
    expect(contrast(a!, b!)).toBeGreaterThanOrEqual(min);
  });
});
