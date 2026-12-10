<script lang="ts">
  import { keyLabel } from '../keys';
  import type { KeySummary } from '../summary';

  interface Props {
    summarize?: (key: string) => KeySummary;
    accentFor?: (s: KeySummary) => string | undefined;
    selected?: string | null;
    pressed?: ReadonlySet<string>;
    onselect?: (key: string) => void;
  }

  let {
    summarize = (k) => ({ main: keyLabel(k), kind: 'default' }),
    accentFor = () => undefined,
    selected = null,
    pressed = new Set(),
    onselect,
  }: Props = $props();

  /** Clickable zones on a stylised mouse, in a 200×300 box. */
  const ZONES: { name: string; d: string }[] = [
    { name: 'mlft', d: 'M100 20 C55 20 30 50 30 105 L30 120 L94 120 L94 20 Z' },
    { name: 'mrgt', d: 'M106 20 L106 120 L170 120 L170 105 C170 50 145 20 106 20 Z' },
    { name: 'mwu', d: 'M91 42 a9 9 0 0 1 18 0 v18 h-18 Z' },
    { name: 'mmid', d: 'M91 62 h18 v12 h-18 Z' },
    { name: 'mwd', d: 'M91 76 h18 v18 a9 9 0 0 1 -18 0 Z' },
    { name: 'mfwd', d: 'M22 140 h12 a4 4 0 0 1 4 4 v32 a4 4 0 0 1 -4 4 h-12 Z' },
    { name: 'mbck', d: 'M22 188 h12 a4 4 0 0 1 4 4 v32 a4 4 0 0 1 -4 4 h-12 Z' },
  ];

  const BODY =
    'M100 14 C50 14 24 48 24 108 L24 210 C24 262 58 292 100 292 C142 292 176 262 176 210 L176 108 C176 48 150 14 100 14 Z';

  const ORDER = ['mlft', 'mrgt', 'mmid', 'mwu', 'mwd', 'mbck', 'mfwd'];

  function activate(e: KeyboardEvent, name: string) {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      onselect?.(name);
    }
  }
</script>

<div class="flex items-start gap-4">
  <svg viewBox="0 0 200 300" class="w-36 shrink-0" role="group" aria-label="Mouse">
    <path class="body" d={BODY} />
    {#each ZONES as z (z.name)}
      {@const s = summarize(z.name)}
      <path
        class="zone"
        class:pressed={pressed.has(z.name)}
        class:selected={selected === z.name}
        class:changed={s.kind !== 'default' && !s.inherited}
        style:--accent-key={accentFor(s)}
        d={z.d}
        role="button"
        tabindex="0"
        aria-label="{keyLabel(z.name)}: {s.main}"
        onclick={() => onselect?.(z.name)}
        onkeydown={(e) => activate(e, z.name)}
      >
        <title>{z.name}</title>
      </path>
    {/each}
  </svg>

  <ul class="grid flex-1 gap-1 text-xs">
    {#each ORDER as name (name)}
      {@const s = summarize(name)}
      <li>
        <button
          class="chip"
          class:selected={selected === name}
          class:pressed={pressed.has(name)}
          class:inherited={s.inherited}
          style:--accent-key={accentFor(s)}
          onclick={() => onselect?.(name)}
        >
          <span class="text-muted">{keyLabel(name)}</span>
          <span class="font-semibold">{s.main}{s.sub ? ` / ${s.sub}` : ''}</span>
        </button>
      </li>
    {/each}
  </ul>
</div>

<style>
  .body {
    fill: var(--mouse-body);
    stroke: var(--key-side);
    stroke-width: 2;
  }
  .zone {
    fill: var(--key-top);
    stroke: var(--key-side);
    stroke-width: 1.5;
    cursor: pointer;
    outline: none;
    transition: fill 90ms ease;
  }
  .zone:hover {
    fill: color-mix(in oklch, var(--key-top) 85%, var(--accent));
  }
  .zone.changed {
    fill: color-mix(in oklch, var(--key-top) 75%, var(--accent-key, var(--accent)));
  }
  .zone.pressed {
    fill: var(--key-pressed);
  }
  .zone.selected,
  .zone:focus-visible {
    stroke: var(--key-selected);
    stroke-width: 3;
  }
  .chip {
    display: flex;
    width: 100%;
    justify-content: space-between;
    gap: 0.75rem;
    border: 1px solid var(--border);
    border-left: 3px solid var(--accent-key, var(--border));
    border-radius: 0.5rem;
    background: var(--panel);
    padding: 0.3rem 0.6rem;
    text-align: left;
    cursor: pointer;
  }
  .chip:hover {
    background: var(--panel-2);
  }
  .chip.selected {
    border-color: var(--accent);
  }
  .chip.pressed {
    background: var(--key-pressed);
  }
  .chip.inherited span:last-child {
    opacity: 0.5;
  }
</style>
