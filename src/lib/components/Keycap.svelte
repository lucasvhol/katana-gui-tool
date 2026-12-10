<script lang="ts">
  import { keyLabel } from '../keys';
  import type { KeySummary } from '../summary';

  interface Props {
    name: string;
    /** Position and size in px. */
    x: number;
    y: number;
    w: number;
    h: number;
    summary: KeySummary;
    accent?: string | undefined;
    selected?: boolean;
    pressed?: boolean;
    compact?: boolean;
    onselect?: (name: string) => void;
  }

  let {
    name,
    x,
    y,
    w,
    h,
    summary,
    accent,
    selected = false,
    pressed = false,
    compact = false,
    onselect,
  }: Props = $props();

  const INSET = 2;
  const DEPTH = 4;

  let changed = $derived(summary.kind !== 'default' && !summary.inherited);
  /** Shrink text to fit the keycap width (approx. 0.6em per glyph). */
  function fit(text: string, max: number): number {
    const room = w - INSET * 2 - 6;
    return Math.max(5, Math.min(max, room / (Math.max(text.length, 1) * 0.6)));
  }

  let mainSize = $derived(fit(summary.main, compact ? Math.min(11, h * 0.4) : 13));
  let subSize = $derived(fit(summary.sub ?? '', compact ? h * 0.3 : 9));
  let topH = $derived(h - INSET * 2 - DEPTH);
  let legend = $derived(keyLabel(name));
</script>

<g
  class="keycap"
  class:pressed
  class:selected
  class:inherited={summary.inherited}
  class:changed
  transform="translate({x} {y})"
  role="button"
  tabindex="0"
  aria-label="{legend}: {summary.main}{summary.sub ? `, hold ${summary.sub}` : ''}"
  aria-pressed={selected}
  onclick={() => onselect?.(name)}
  onkeydown={(e) => {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      onselect?.(name);
    }
  }}
  style:--accent-key={accent}
>
  <title>{name}</title>
  <!-- side / shadow -->
  <rect class="side" x={INSET} y={INSET} width={w - INSET * 2} height={h - INSET * 2} rx="7" />
  <!-- top face -->
  <g class="face">
    <rect class="top" x={INSET + 1} y={INSET} width={w - INSET * 2 - 2} height={topH} rx="6" />
    {#if accent}
      <rect class="accent-bar" x={INSET + 6} y={INSET + topH - 4} width={w - INSET * 2 - 12} height="2.5" rx="1.25" />
    {/if}
    {#if !compact}
      <text class="legend" x={INSET + 7} y={INSET + 12}>{legend}</text>
    {/if}
    {#if summary.sub}
      <text class="main" x={w / 2} y={INSET + topH / 2 + (compact ? 0 : 3)} font-size={mainSize * 0.9}>
        {summary.main}
      </text>
      <text class="sub" x={w / 2} y={INSET + topH / 2 + (compact ? 11 : 14)} font-size={subSize}>{summary.sub}</text>
    {:else}
      <text
        class="main"
        x={w / 2}
        y={INSET + topH / 2 + mainSize * 0.35}
        font-size={mainSize}
      >
        {summary.main}
      </text>
    {/if}
  </g>
</g>

<style>
  .keycap {
    cursor: pointer;
    outline: none;
  }
  .side {
    fill: var(--key-side);
  }
  .top {
    fill: var(--key-top);
    stroke: color-mix(in oklch, var(--key-side) 60%, transparent);
    stroke-width: 1;
    transition: fill 90ms ease;
  }
  .face {
    transition: transform 70ms ease;
  }
  .keycap:hover .top {
    fill: color-mix(in oklch, var(--key-top) 88%, var(--accent));
  }
  .keycap.changed .top {
    fill: color-mix(in oklch, var(--key-top) 86%, var(--accent-key, var(--accent)));
  }
  .keycap.pressed .face {
    transform: translateY(3px);
  }
  .keycap.pressed .top {
    fill: var(--key-pressed);
  }
  .keycap.selected .side,
  .keycap:focus-visible .side {
    stroke: var(--key-selected);
    stroke-width: 2.5;
  }
  .keycap.inherited .main,
  .keycap.inherited .sub {
    opacity: 0.45;
  }
  .keycap.inherited .top {
    stroke: var(--key-transparent);
    stroke-dasharray: 3 3;
  }
  .accent-bar {
    fill: var(--accent-key, var(--accent));
  }
  text {
    pointer-events: none;
    font-family: var(--font-sans);
  }
  .legend {
    fill: var(--key-legend);
    font-size: 8.5px;
  }
  .main {
    fill: var(--key-label);
    font-weight: 600;
    text-anchor: middle;
  }
  .sub {
    fill: var(--accent-key, var(--accent));
    font-weight: 600;
    text-anchor: middle;
  }
</style>
