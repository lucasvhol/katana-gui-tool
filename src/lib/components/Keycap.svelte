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
    /** Roving tabindex: only one key in a keyboard is a Tab stop. */
    tabbable?: boolean;
    onselect?: (name: string) => void;
    onfocus?: (name: string) => void;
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
    tabbable = false,
    onselect,
    onfocus,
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

  /** The corner legend only adds information when the key does something else. */
  let showLegend = $derived(!compact && (summary.main !== legend || !!summary.sub));

  /**
   * Spoken name: starts with exactly the visible text (so voice control can
   * target it), then explains it in words.
   */
  let spoken = $derived.by(() => {
    const visible = [showLegend ? legend : '', summary.main, summary.sub ?? ''].filter(Boolean).join(' ');
    let explain: string;
    if (summary.kind === 'default') explain = summary.inherited ? 'normal, from base layer' : 'unchanged';
    else if (summary.sub) explain = `tap for ${summary.main}, hold for ${summary.sub.replace('⇧ ', 'layer ')}`;
    else explain = `sends ${summary.main.replace('⇧ ', 'layer ').replace('⇥ ', 'switch to layer ')}`;
    return `${visible}. ${explain}${summary.inherited && summary.kind !== 'default' ? ', from base layer' : ''}`;
  });
</script>

<g
  class="keycap"
  class:pressed
  class:selected
  class:inherited={summary.inherited}
  class:changed
  transform="translate({x} {y})"
  role="button"
  tabindex={tabbable ? 0 : -1}
  data-key={name}
  aria-label={spoken}
  onfocus={() => onfocus?.(name)}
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
  <!-- side / shadow -->
  <rect class="side" x={INSET} y={INSET} width={w - INSET * 2} height={h - INSET * 2} rx="7" />
  <!-- top face -->
  <g class="face">
    <rect class="top" x={INSET + 1} y={INSET} width={w - INSET * 2 - 2} height={topH} rx="6" />
    {#if accent}
      <rect class="accent-bar" x={INSET + 6} y={INSET + topH - 4} width={w - INSET * 2 - 12} height="2.5" rx="1.25" />
    {/if}
    {#if showLegend}
      <text class="legend" x={INSET + 7} y={INSET + 12}>{legend}{' '}</text>
    {/if}
    {#if summary.sub}
      <text class="main" x={w / 2} y={INSET + topH / 2 + (compact ? 0 : 3)} font-size={mainSize * 0.9}>
        {summary.main}{' '}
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
    stroke: var(--key-side);
    stroke-width: 1;
    transition: fill 90ms ease;
  }
  .face {
    transition: transform 70ms ease;
  }
  .keycap:hover .top {
    fill: color-mix(in oklch, var(--key-top) 88%, var(--accent));
  }
  /* Changed keys differ in lightness and keep a coloured bar, so the cue
     does not depend on telling hues apart. */
  .keycap.changed .top {
    fill: var(--key-changed);
  }
  .keycap.pressed .face {
    transform: translateY(3px);
  }
  .keycap.pressed .top {
    fill: var(--key-pressed);
  }
  .keycap.selected .side {
    stroke: var(--key-selected);
    stroke-width: 3;
  }
  .keycap:focus-visible .side {
    stroke: var(--key-selected);
    stroke-width: 3;
    stroke-dasharray: 4 3;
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
    font-size: 10px;
  }
  .main {
    fill: var(--key-label);
    font-weight: 600;
    text-anchor: middle;
  }
  .sub {
    fill: var(--key-legend);
    font-weight: 600;
    text-anchor: middle;
  }
</style>
