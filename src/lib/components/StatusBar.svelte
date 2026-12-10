<script lang="ts">
  import { runner } from '../runner.svelte';
  import { studio } from '../state.svelte';
  import { ui } from '../ui.svelte';
</script>

<footer aria-label="Status" class="flex h-9 shrink-0 items-center gap-3 border-t border-border bg-panel px-3 text-xs">
  {#if !studio.native}
    <span class="rounded bg-panel-2 px-1.5 py-0.5 text-muted" title="Validation and saving need the desktop app">Browser preview</span>
  {:else if studio.problem}
    <span class="flex min-w-0 items-center gap-1.5 text-err">
      <span class="size-2 shrink-0 rounded-full bg-err"></span>
      <span class="truncate">
        {studio.problem.message}{#if studio.problem.line}&nbsp;(line {studio.problem.line}){/if}
      </span>
    </span>
  {:else}
    <span class="flex items-center gap-1.5 text-ok"><span class="size-2 rounded-full bg-ok"></span>Valid for kanata</span>
  {/if}

  {#if studio.error}
    <span class="truncate text-err">{studio.error}</span>
  {:else if studio.notice}
    <span class="truncate text-muted">{studio.notice}</span>
  {/if}

  <span class="ml-auto flex items-center gap-3">
    {#if runner.state.status.state === 'failed'}
      <button
        class="text-err underline"
        onclick={() => {
          ui.setMode('advanced');
          runner.showLogs = true;
        }}>kanata failed, show details</button
      >
    {/if}
    {#if ui.advanced}
    <label class="flex cursor-pointer items-center gap-1.5 text-muted">
      <input type="checkbox" class="accent-[var(--accent)]" bind:checked={runner.showLogs} />
      Logs
    </label>
    <label class="flex cursor-pointer items-center gap-1.5 text-muted">
      <input type="checkbox" class="accent-[var(--accent)]" bind:checked={studio.showKbd} />
      Show .kbd
    </label>
    {/if}
  </span>
</footer>
