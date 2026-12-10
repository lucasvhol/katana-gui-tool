<script lang="ts">
  import { theme, type ThemeChoice } from '../theme.svelte';

  const OPTIONS: { value: ThemeChoice; label: string; icon: string }[] = [
    { value: 'light', label: 'Light', icon: '☀' },
    { value: 'system', label: 'System', icon: '◐' },
    { value: 'dark', label: 'Dark', icon: '☾' },
  ];
</script>

<div class="flex rounded-lg border border-border bg-panel-2 p-0.5" role="radiogroup" aria-label="Theme">
  {#each OPTIONS as o (o.value)}
    <button
      role="radio"
      aria-checked={theme.choice === o.value}
      title={o.label}
      class="rounded-md px-2 py-1 text-xs transition-colors {theme.choice === o.value
        ? 'bg-panel text-fg shadow-sm'
        : 'text-muted hover:text-fg'}"
      onclick={() => theme.set(o.value)}
    >
      <span aria-hidden="true">{o.icon}</span>
      {o.label}
    </button>
  {/each}
</div>
