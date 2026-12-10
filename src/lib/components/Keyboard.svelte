<script lang="ts">
  import { keyLabel } from '../keys';
  import type { KeyboardLayout } from '../layout';
  import type { KeySummary } from '../summary';
  import Keycap from './Keycap.svelte';

  interface Props {
    layout: KeyboardLayout;
    /** Pixels per layout unit. */
    unit?: number;
    summarize?: (key: string) => KeySummary;
    accentFor?: (s: KeySummary) => string | undefined;
    selected?: string | null;
    pressed?: ReadonlySet<string>;
    compact?: boolean;
    onselect?: (key: string) => void;
  }

  let {
    layout,
    unit = 54,
    summarize = (k) => ({ main: keyLabel(k), kind: 'default' }),
    accentFor = () => undefined,
    selected = null,
    pressed = new Set(),
    compact = false,
    onselect,
  }: Props = $props();

  let svg = $state<SVGSVGElement>();
  /** The key that receives Tab focus (roving tabindex). */
  let current = $state<string | null>(null);
  let tabStop = $derived(
    current && layout.keys.some((k) => k.name === current) ? current : (selected ?? layout.keys[0]?.name ?? null),
  );

  const DIRS: Record<string, [number, number]> = {
    ArrowRight: [1, 0],
    ArrowLeft: [-1, 0],
    ArrowDown: [0, 1],
    ArrowUp: [0, -1],
  };

  /** Nearest key in a direction, by key centres. */
  function neighbour(from: string, [dx, dy]: [number, number]): string | undefined {
    const k = layout.keys.find((x) => x.name === from);
    if (!k) return undefined;
    const cx = k.x + k.w / 2;
    const cy = k.y + k.h / 2;
    let best: { name: string; score: number } | undefined;
    for (const o of layout.keys) {
      if (o === k) continue;
      const ox = o.x + o.w / 2 - cx;
      const oy = o.y + o.h / 2 - cy;
      const along = ox * dx + oy * dy;
      if (along <= 0.01) continue;
      const across = Math.abs(dx !== 0 ? oy : ox);
      const score = along + across * 3;
      if (!best || score < best.score) best = { name: o.name, score };
    }
    return best?.name;
  }

  function onkeydown(e: KeyboardEvent) {
    const dir = DIRS[e.key];
    const from = (e.target as Element | null)?.closest('[data-key]')?.getAttribute('data-key');
    if (!from) return;
    let next: string | undefined;
    if (dir) next = neighbour(from, dir);
    else if (e.key === 'Home') next = layout.keys[0]?.name;
    else if (e.key === 'End') next = layout.keys.at(-1)?.name;
    else return;
    e.preventDefault();
    if (!next) return;
    current = next;
    svg?.querySelector<SVGGElement>(`[data-key="${CSS.escape(next)}"]`)?.focus();
  }
</script>

<svg
  bind:this={svg}
  {onkeydown}
  viewBox="0 0 {layout.width * unit} {layout.height * unit}"
  class="h-auto w-full"
  role="toolbar"
  tabindex="-1"
  aria-label="{layout.name}. Use arrow keys to move between keys, Enter to select."
>
  {#each layout.keys as k (k.name)}
    {@const s = summarize(k.name)}
    <Keycap
      name={k.name}
      x={k.x * unit}
      y={k.y * unit}
      w={k.w * unit}
      h={k.h * unit}
      summary={s}
      accent={accentFor(s)}
      selected={selected === k.name}
      pressed={pressed.has(k.name)}
      {compact}
      tabbable={tabStop === k.name}
      onfocus={(n) => (current = n)}
      {onselect}
    />
  {/each}
</svg>
