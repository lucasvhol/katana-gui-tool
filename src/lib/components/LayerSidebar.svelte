<script lang="ts">
  import { runner } from '../runner.svelte';
  import { studio } from '../state.svelte';

  const PALETTE = ['#4f8cff', '#2fb67c', '#f2994a', '#bb6bd9', '#eb5757', '#56ccf2', '#f2c94c'];

  let adding = $state(false);
  let draft = $state('');
  let renaming = $state<string | null>(null);
  let renameDraft = $state('');

  let layers = $derived(studio.project?.layers ?? []);

  async function add() {
    const name = draft.trim();
    if (!name) return;
    const color = PALETTE[layers.length % PALETTE.length] ?? null;
    await studio.apply({ kind: 'add-layer', name, color });
    if (!studio.error) {
      studio.activeLayer = name;
      draft = '';
      adding = false;
    }
  }

  async function commitRename(from: string) {
    const to = renameDraft.trim();
    renaming = null;
    if (!to || to === from) return;
    await studio.apply({ kind: 'rename-layer', from, to });
    if (!studio.error && studio.activeLayer === from) studio.activeLayer = to;
  }

  function focus(node: HTMLInputElement) {
    node.focus();
    node.select();
  }
</script>

<aside class="flex w-56 shrink-0 flex-col gap-3 border-r border-border bg-panel p-3">
  <h2 class="px-1 text-[11px] font-semibold tracking-wider text-muted uppercase">Layers</h2>

  <ul class="flex flex-col gap-1">
    {#each layers as layer, i (layer.name)}
      {@const active = studio.activeLayer === layer.name}
      <li
        class="group flex items-center gap-2 rounded-lg px-2 py-1.5 {active
          ? 'bg-accent/15 text-fg'
          : 'text-muted hover:bg-panel-2 hover:text-fg'}"
      >
        <label class="relative size-3 shrink-0 cursor-pointer" title="Layer colour">
          <span
            class="absolute inset-0 rounded-full border border-border"
            style:background={layer.color ?? 'var(--muted)'}
          ></span>
          <input
            type="color"
            class="absolute inset-0 cursor-pointer opacity-0"
            value={layer.color ?? '#888888'}
            onchange={(e) =>
              studio.apply({ kind: 'set-layer-color', name: layer.name, color: e.currentTarget.value })}
          />
        </label>

        {#if renaming === layer.name}
          <input
            class="min-w-0 flex-1 rounded border border-accent bg-panel px-1 text-sm"
            bind:value={renameDraft}
            use:focus
            onblur={() => commitRename(layer.name)}
            onkeydown={(e) => {
              if (e.key === 'Enter') e.currentTarget.blur();
              if (e.key === 'Escape') renaming = null;
            }}
          />
        {:else}
          <button
            class="min-w-0 flex-1 truncate text-left text-sm font-medium"
            onclick={() => (studio.activeLayer = layer.name)}
            ondblclick={() => {
              renaming = layer.name;
              renameDraft = layer.name;
            }}
            title="Click to edit, double-click to rename"
          >
            {layer.name}
            {#if i === 0}<span class="ml-1 text-[10px] text-muted">base</span>{/if}
          </button>
        {/if}

        {#if runner.state.activeLayer === layer.name}
          <span class="size-1.5 shrink-0 animate-pulse rounded-full bg-ok" title="kanata is on this layer"></span>
        {:else if runner.state.tcpConnected && runner.state.layerNames.includes(layer.name)}
          <button
            class="invisible text-[10px] text-muted group-hover:visible hover:text-ok"
            title="Switch kanata to this layer"
            aria-label="Switch kanata to {layer.name}"
            onclick={() => runner.changeLayer(layer.name)}>▶</button
          >
        {/if}
        {#if i > 0}
          <button
            class="invisible text-xs text-muted group-hover:visible hover:text-err"
            title="Remove layer"
            aria-label="Remove {layer.name}"
            onclick={() => studio.apply({ kind: 'remove-layer', name: layer.name })}>✕</button
          >
        {/if}
      </li>
    {/each}
  </ul>

  {#if adding}
    <form
      class="flex gap-1"
      onsubmit={(e) => {
        e.preventDefault();
        void add();
      }}
    >
      <input
        class="min-w-0 flex-1 rounded-md border border-border bg-panel-2 px-2 py-1 text-sm"
        placeholder="layer name"
        bind:value={draft}
        use:focus
        onkeydown={(e) => e.key === 'Escape' && (adding = false)}
      />
      <button class="rounded-md bg-accent px-2 text-sm text-accent-fg">Add</button>
    </form>
  {:else}
    <button
      class="rounded-lg border border-dashed border-border px-2 py-1.5 text-sm text-muted hover:border-accent hover:text-fg"
      onclick={() => (adding = true)}>+ New layer</button
    >
  {/if}

  <div class="mt-auto space-y-1 px-1 text-[11px] leading-relaxed text-muted">
    <p><span class="font-semibold">▽ dashed</span> keys inherit from the base layer.</p>
    <p>Hold-actions show in the layer's colour.</p>
    <p><span class="text-ok">●</span> marks the layer kanata is on.</p>
  </div>
</aside>
