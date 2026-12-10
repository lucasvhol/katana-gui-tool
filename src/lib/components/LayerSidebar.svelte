<script lang="ts">
  import { runner } from '../runner.svelte';
  import { studio } from '../state.svelte';

  // Okabe-Ito: distinguishable with the common forms of colour blindness.
  // Layer names are always shown as text too, so colour is never the only cue.
  const PALETTE = ['#0072B2', '#E69F00', '#009E73', '#CC79A7', '#D55E00', '#56B4E9', '#F0E442'];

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

<aside class="flex w-60 shrink-0 flex-col gap-3 border-r border-border bg-panel p-3" aria-labelledby="layers-title" data-tour="layers">
  <div class="px-1">
    <h2 id="layers-title" class="text-xs font-semibold tracking-wider text-muted uppercase">Layers</h2>
    <p class="mt-1 text-xs text-muted">Like Shift for your whole keyboard: a layer changes what keys do while it is on.</p>
  </div>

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
            class="absolute inset-0 rounded-full border border-border-strong"
            style:background={layer.color ?? 'var(--muted)'}
          ></span>
          <input
            type="color"
            aria-label="Colour of layer {layer.name}"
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
          <span class="shrink-0 rounded bg-ok px-1 text-[10px] font-semibold text-accent-fg" title="kanata is on this layer">live</span>
        {:else if runner.state.tcpConnected && runner.state.layerNames.includes(layer.name)}
          <button
            class="text-[10px] text-muted opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 hover:text-ok focus:opacity-100"
            title="Switch kanata to this layer"
            aria-label="Switch kanata to {layer.name}"
            onclick={() => runner.changeLayer(layer.name)}>▶</button
          >
        {/if}
        {#if i > 0}
          <button
            class="text-xs text-muted opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 hover:text-err focus:opacity-100"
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

</aside>
