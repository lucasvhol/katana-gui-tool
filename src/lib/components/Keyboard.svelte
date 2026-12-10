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
</script>

<svg
  viewBox="0 0 {layout.width * unit} {layout.height * unit}"
  class="h-auto w-full"
  role="group"
  aria-label={layout.name}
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
      {onselect}
    />
  {/each}
</svg>
