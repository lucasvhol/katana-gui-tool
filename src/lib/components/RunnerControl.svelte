<script lang="ts">
  import { runner } from '../runner.svelte';
  import { ui } from '../ui.svelte';

  let status = $derived(runner.state.status);

  let label = $derived.by(() => {
    switch (status.state) {
      case 'stopped':
        return 'Stopped';
      case 'starting':
        return runner.state.mode === 'external' ? 'Waiting for kanata' : 'Starting';
      case 'running':
        return runner.state.tcpConnected ? 'Running' : 'Connecting';
      case 'restarting':
        return `Restarting (${status.attempt})`;
      case 'failed':
        return 'Failed';
    }
  });

  let tone = $derived(
    status.state === 'running' && runner.state.tcpConnected
      ? 'bg-ok'
      : status.state === 'failed'
        ? 'bg-err'
        : status.state === 'stopped'
          ? 'bg-muted'
          : 'bg-accent animate-pulse',
  );

  let title = $derived(
    status.state === 'failed'
      ? status.message
      : status.state === 'stopped' && status.reason
        ? status.reason
        : runner.kanata?.path
          ? `kanata ${runner.kanata.version ?? ''} at ${runner.kanata.path}`
          : 'kanata not found',
  );
</script>

<div class="flex items-center gap-1.5">
  {#snippet pill()}
    <span class="size-2.5 rounded-full {tone}" aria-hidden="true"></span>
    <span class="font-medium">kanata</span>
    <span class="text-muted">{label}</span>
    {#if runner.state.activeLayer}
      <span class="rounded bg-panel px-1.5 font-mono text-[10px]">{runner.state.activeLayer}</span>
    {/if}
  {/snippet}
  {#if ui.advanced}
    <button
      class="flex items-center gap-2 rounded-lg border border-border-strong bg-panel-2 px-2.5 py-1.5 text-xs"
      {title}
      aria-label="kanata {label}{runner.state.activeLayer ? `, layer ${runner.state.activeLayer}` : ''}. Show logs"
      onclick={() => (runner.showLogs = !runner.showLogs)}
    >
      {@render pill()}
    </button>
  {:else}
    <div class="flex items-center gap-2 rounded-lg border border-border bg-panel-2 px-2.5 py-1.5 text-xs" {title} role="status">
      {@render pill()}
    </div>
  {/if}

  <button
    class="rounded-lg border px-2.5 py-1 text-xs font-medium disabled:opacity-50 {runner.active
      ? 'border-border hover:border-err hover:text-err'
      : 'border-ok text-ok hover:bg-ok hover:text-[var(--bg)]'}"
    disabled={runner.busy}
    onclick={runner.toggle}
  >
    {runner.active ? '■ Stop kanata' : '▶ Start kanata'}
  </button>

  <button
    class="rounded-lg border border-border px-2 py-1 text-xs hover:border-accent disabled:opacity-40"
    disabled={!runner.state.tcpConnected || runner.busy}
    title="Make kanata re-read the saved config"
    aria-label="Reload kanata"
    onclick={runner.reload}>⟳</button
  >

  <button
    class="rounded-lg border border-border px-2 py-1 text-xs hover:border-accent"
    title="Settings"
    aria-label="Settings"
    onclick={() => (runner.showSettings = true)}>⚙</button
  >
</div>
