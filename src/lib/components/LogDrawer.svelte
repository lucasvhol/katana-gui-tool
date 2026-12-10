<script lang="ts">
  import { runner } from '../runner.svelte';

  let box = $state<HTMLDivElement>();
  let stick = $state(true);

  const time = (ms: number | null) =>
    ms === null ? '' : new Date(ms).toLocaleTimeString([], { hour12: false });

  const tone = (text: string, stream: string) =>
    stream === 'studio'
      ? 'text-accent'
      : /\b(ERROR|error|panicked)\b/.test(text)
        ? 'text-err'
        : /\bWARN/.test(text)
          ? 'text-[oklch(72%_0.15_80)]'
          : '';

  // Keep scrolled to the bottom unless the user scrolled up.
  $effect(() => {
    void runner.logs.length;
    if (stick && box) queueMicrotask(() => box && (box.scrollTop = box.scrollHeight));
  });

  let failure = $derived(runner.state.status.state === 'failed' ? runner.state.status.message : null);
</script>

<section class="flex h-56 shrink-0 flex-col border-t border-border bg-panel">
  <header class="flex items-center gap-3 border-b border-border px-3 py-1.5 text-xs">
    <span class="font-semibold">kanata output</span>
    <span class="text-muted">{runner.logs.length} lines</span>
    <button class="ml-auto text-muted hover:text-fg" onclick={() => (runner.logs = [])}>Clear</button>
    <button class="text-muted hover:text-fg" aria-label="Close logs" onclick={() => (runner.showLogs = false)}>✕</button>
  </header>
  {#if failure}
    <pre class="border-b border-border bg-err/10 px-3 py-2 font-mono text-xs whitespace-pre-wrap text-err select-text">{failure}</pre>
  {/if}
  <div
    bind:this={box}
    class="flex-1 overflow-auto px-3 py-1 font-mono text-[11px] leading-5 select-text"
    onscroll={() => box && (stick = box.scrollHeight - box.scrollTop - box.clientHeight < 24)}
  >
    {#each runner.logs as line, i (i)}
      <div class="flex gap-3 {tone(line.text, line.stream)}">
        <span class="shrink-0 text-muted">{time(line.tsMs)}</span>
        <span class="whitespace-pre-wrap">{line.text}</span>
      </div>
    {:else}
      <p class="py-4 text-center font-sans text-muted">No output yet. Start kanata to see its log here.</p>
    {/each}
  </div>
</section>
