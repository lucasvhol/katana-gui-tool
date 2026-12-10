<script lang="ts">
  import { keyLabel, MOD_ORDER } from '../keys';
  import { picker } from '../picker.svelte';
  import { studio } from '../state.svelte';
  import { actionText } from '../summary';
  import type { Action, Mod } from '../types';

  type Tab = 'key' | 'tap-hold' | 'layer' | 'other';
  type Slot = 'tap' | 'hold';

  const MOD_LABEL: Record<Mod, string> = { ctrl: 'Ctrl', shift: 'Shift', alt: 'Alt', altgr: 'AltGr', meta: 'Win' };


  let action = $derived(studio.selectedAction);
  let layers = $derived(studio.project?.layers.map((l) => l.name) ?? []);
  let otherLayers = $derived(layers.filter((l) => l !== studio.activeLayer));

  let tab = $state<Tab>('key');
  let slot = $state<Slot>('tap');
  let mods = $state<Mod[]>([]);
  let raw = $state('');

  // Follow the selected key's current action.
  $effect(() => {
    const a = action;
    if (!a) {
      tab = 'key';
      mods = [];
      return;
    }
    if (a.kind === 'key') {
      tab = 'key';
      mods = [...a.mods];
    } else if (a.kind === 'tap-hold') tab = 'tap-hold';
    else if (a.kind === 'layer-while-held' || a.kind === 'layer-switch') tab = 'layer';
    else tab = 'other';
    if (a.kind === 'raw') raw = a.text;
  });

  const keyAction = (name: string, m: Mod[] = []): Action => ({ kind: 'key', name, mods: m });

  function pickKey(name: string) {
    if (tab === 'key') {
      studio.setAction(keyAction(name, mods));
    } else if (tab === 'tap-hold') {
      const th = currentTapHold();
      studio.setAction({ ...th, [slot]: keyAction(name) });
    }
  }

  function openPicker(target: 'key' | Slot) {
    if (target !== 'key') slot = target;
    const what = target === 'key' ? 'send' : `send on ${target}`;
    picker.show(`What should ${keyLabel(studio.selectedKey ?? '')} ${what}?`, pickKey);
  }

  function toggleMod(m: Mod) {
    mods = mods.includes(m) ? mods.filter((x) => x !== m) : [...mods, m];
    if (action?.kind === 'key') studio.setAction(keyAction(action.name, mods));
  }

  function currentTapHold(): Extract<Action, { kind: 'tap-hold' }> {
    if (action?.kind === 'tap-hold') return action;
    const tap = action && action.kind !== 'transparent' ? action : keyAction(studio.selectedKey ?? 'spc');
    return { kind: 'tap-hold', tap, hold: { kind: 'layer-while-held', layer: otherLayers[0] ?? 'base' }, tapMs: 200, holdMs: 200 };
  }

  function setTiming(field: 'tapMs' | 'holdMs', value: number) {
    studio.setAction({ ...currentTapHold(), [field]: value });
  }

  const tabs: { id: Tab; label: string }[] = [
    { id: 'key', label: 'Key' },
    { id: 'tap-hold', label: 'Tap / Hold' },
    { id: 'layer', label: 'Layer' },
    { id: 'other', label: 'Other' },
  ];

  const btn = 'rounded-md border border-border bg-panel-2 px-2 py-1 text-xs hover:border-accent';
  const btnOn = 'rounded-md border border-accent bg-accent px-2 py-1 text-xs text-accent-fg';
</script>

<aside class="flex w-[24rem] shrink-0 flex-col gap-4 overflow-y-auto border-l border-border bg-panel p-4">
  {#if !studio.selectedKey}
    <div class="m-auto max-w-56 text-center text-sm text-muted">
      <p class="mb-2 text-3xl">⌨</p>
      <p>Click a key or mouse button to configure it, or use <b>Press to select</b> and press it.</p>
    </div>
  {:else}
    <header class="flex items-start justify-between gap-2">
      <div>
        <p class="text-[11px] tracking-wider text-muted uppercase">Layer {studio.activeLayer}</p>
        <h2 class="text-lg font-semibold">
          {keyLabel(studio.selectedKey)}
          <code class="ml-1 rounded bg-panel-2 px-1.5 py-0.5 font-mono text-xs text-muted">{studio.selectedKey}</code>
        </h2>
        <p class="mt-1 text-sm">
          {#if action}
            → <span class="font-semibold text-accent">{actionText(action, studio.project ?? undefined)}</span>
          {:else}
            <span class="text-muted">{studio.activeLayer === layers[0] ? 'Default behaviour' : 'Transparent (inherits base)'}</span>
          {/if}
        </p>
      </div>
      {#if action}
        <button class={btn} onclick={() => studio.setAction(null)} title="Reset to default">Reset</button>
      {/if}
    </header>

    <div class="flex rounded-lg bg-panel-2 p-0.5" role="tablist">
      {#each tabs as t (t.id)}
        <button
          role="tab"
          aria-selected={tab === t.id}
          class="flex-1 rounded-md py-1 text-xs font-medium {tab === t.id ? 'bg-panel shadow-sm' : 'text-muted hover:text-fg'}"
          onclick={() => {
            tab = t.id;
            if (t.id === 'tap-hold' && action?.kind !== 'tap-hold') studio.setAction(currentTapHold());
          }}>{t.label}</button
        >
      {/each}
    </div>

    {#if tab === 'key'}
      <section class="space-y-3">
        <div>
          <p class="mb-1.5 text-xs text-muted">Modifiers held with the key</p>
          <div class="flex flex-wrap gap-1">
            {#each MOD_ORDER as m (m)}
              <button class={mods.includes(m) ? btnOn : btn} onclick={() => toggleMod(m)}>{MOD_LABEL[m]}</button>
            {/each}
          </div>
        </div>
        <button
          class="flex w-full items-center justify-between rounded-xl border-2 border-dashed border-border p-3 text-left hover:border-accent hover:bg-accent/5"
          onclick={() => openPicker('key')}
        >
          <span>
            <span class="block text-[11px] text-muted uppercase">Sends</span>
            <span class="text-base font-semibold">{action?.kind === 'key' ? actionText(action) : 'Choose a key…'}</span>
          </span>
          <span class="rounded-lg bg-accent px-3 py-1.5 text-xs font-semibold text-accent-fg">⌨ Choose key</span>
        </button>
        <p class="text-xs text-muted">Keyboard keys, mouse buttons, media, numpad and F13–F24.</p>
      </section>
    {:else if tab === 'tap-hold'}
      {@const th = action?.kind === 'tap-hold' ? action : undefined}
      <section class="space-y-3">
        <div class="grid grid-cols-2 gap-2">
          {#each ['tap', 'hold'] as const as s (s)}
            <button
              class="rounded-lg border p-2 text-left {slot === s ? 'border-accent bg-accent/10' : 'border-border'}"
              onclick={() => openPicker(s)}
              title="Choose the {s} key"
            >
              <span class="block text-[11px] text-muted uppercase">{s}</span>
              <span class="text-sm font-semibold">{th ? actionText(th[s], studio.project ?? undefined) : '…'}</span>
              <span class="mt-1 block text-[10px] text-accent">⌨ Change</span>
            </button>
          {/each}
        </div>
        <p class="text-xs text-muted">Click Tap or Hold to choose a key, or make hold a layer:</p>
        <div class="flex flex-wrap gap-1">
          {#each otherLayers as l (l)}
            <button
              class={btn}
              style:border-left={`3px solid ${studio.layerColor(l) ?? 'var(--border)'}`}
              onclick={() => studio.setAction({ ...currentTapHold(), hold: { kind: 'layer-while-held', layer: l } })}
              >Hold → {l}</button
            >
          {/each}
        </div>
        {#if th}
          {#each [['tapMs', 'Tap timeout'], ['holdMs', 'Hold timeout']] as const as [field, label] (field)}
            <label class="block text-xs">
              <span class="flex justify-between text-muted"><span>{label}</span><span class="font-mono">{th[field]} ms</span></span>
              <input
                type="range"
                min="100"
                max="500"
                step="10"
                value={th[field]}
                class="w-full accent-[var(--accent)]"
                onchange={(e) => setTiming(field, Number(e.currentTarget.value))}
              />
            </label>
          {/each}
        {/if}
      </section>
    {:else if tab === 'layer'}
      <section class="space-y-2">
        {#each otherLayers as l (l)}
          {@const held = action?.kind === 'layer-while-held' && action.layer === l}
          {@const sw = action?.kind === 'layer-switch' && action.layer === l}
          <div
            class="flex items-center justify-between rounded-lg border border-border p-2"
            style:border-left={`3px solid ${studio.layerColor(l) ?? 'var(--border)'}`}
          >
            <span class="text-sm font-medium">{l}</span>
            <span class="flex gap-1">
              <button class={held ? btnOn : btn} onclick={() => studio.setAction({ kind: 'layer-while-held', layer: l })}>While held</button>
              <button class={sw ? btnOn : btn} onclick={() => studio.setAction({ kind: 'layer-switch', layer: l })}>Switch to</button>
            </span>
          </div>
        {:else}
          <p class="text-sm text-muted">Create another layer first.</p>
        {/each}
      </section>
    {:else}
      <section class="space-y-3">
        <div class="flex gap-1">
          <button class={action?.kind === 'no-op' ? btnOn : btn} onclick={() => studio.setAction({ kind: 'no-op' })}>Disable key</button>
          <button class={btn} onclick={() => studio.setAction(null)}>Transparent / default</button>
        </div>
        <label class="block text-xs text-muted">
          Raw kanata action (advanced)
          <textarea
            class="mt-1 h-20 w-full rounded-md border border-border bg-panel-2 p-2 font-mono text-xs text-fg"
            placeholder="(macro a b c)"
            bind:value={raw}
          ></textarea>
        </label>
        <button class={btnOn} disabled={!raw.trim()} onclick={() => studio.setAction({ kind: 'raw', text: raw.trim() })}>Apply raw action</button>
      </section>
    {/if}

  {/if}
</aside>
