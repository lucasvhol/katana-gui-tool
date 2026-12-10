<script lang="ts">
  import { keyLabel, MOD_ORDER } from '../keys';
  import { picker } from '../picker.svelte';
  import { studio } from '../state.svelte';
  import { actionText } from '../summary';
  import type { Action, Mod } from '../types';
  import { ui } from '../ui.svelte';

  type Tab = 'key' | 'tap-hold' | 'layer' | 'more';
  type Slot = 'tap' | 'hold';

  const MOD_LABEL: Record<Mod, string> = { ctrl: 'Ctrl', shift: 'Shift', alt: 'Alt', altgr: 'AltGr', meta: 'Win' };

  const TABS: { id: Tab; label: string; hint: string }[] = [
    { id: 'key', label: 'Send a key', hint: 'Make this key type a different key or shortcut.' },
    { id: 'tap-hold', label: 'Tap or hold', hint: 'Do one thing when tapped and another when held.' },
    { id: 'layer', label: 'Change layer', hint: 'Use this key to reach another layer.' },
    { id: 'more', label: 'More', hint: 'Disable the key or reset it.' },
  ];

  let action = $derived(studio.selectedAction);
  let layers = $derived(studio.project?.layers.map((l) => l.name) ?? []);
  let otherLayers = $derived(layers.filter((l) => l !== studio.activeLayer));
  let isBase = $derived(layers[0] === studio.activeLayer);
  let name = $derived(keyLabel(studio.selectedKey ?? ''));

  let tab = $state<Tab>('key');
  let slot = $state<Slot>('tap');
  let mods = $state<Mod[]>([]);
  let raw = $state('');
  let tabEls = $state<Record<Tab, HTMLButtonElement | undefined>>({ key: undefined, 'tap-hold': undefined, layer: undefined, more: undefined });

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
    else tab = 'more';
    if (a.kind === 'raw') raw = a.text;
  });

  const text = (a: Action) => actionText(a, studio.project ?? undefined);

  /** One plain sentence describing what the key does. */
  let sentence = $derived.by(() => {
    const a = action;
    if (!a) return isBase ? `${name} works normally.` : `${name} works the same as on the base layer.`;
    switch (a.kind) {
      case 'key':
        return `${name} sends ${text(a)}.`;
      case 'tap-hold':
        return `Tap ${name} for ${text(a.tap)}, hold it for ${text(a.hold).replace('⇧ ', 'layer ')}.`;
      case 'layer-while-held':
        return `Hold ${name} to use layer ${a.layer}.`;
      case 'layer-switch':
        return `${name} switches to layer ${a.layer} until you switch back.`;
      case 'no-op':
        return `${name} does nothing.`;
      default:
        return `${name} runs a custom action: ${text(a)}.`;
    }
  });

  const keyAction = (k: string, m: Mod[] = []): Action => ({ kind: 'key', name: k, mods: m });

  function pickKey(k: string) {
    if (tab === 'key') {
      void studio.setAction(keyAction(k, mods));
    } else if (tab === 'tap-hold') {
      void studio.setAction({ ...currentTapHold(), [slot]: keyAction(k) });
    }
  }

  function openPicker(target: 'key' | Slot) {
    if (target !== 'key') slot = target;
    const what = target === 'key' ? 'send' : `do when ${target === 'tap' ? 'tapped' : 'held'}`;
    picker.show(`What should ${name} ${what}?`, pickKey);
  }

  function toggleMod(m: Mod) {
    mods = mods.includes(m) ? mods.filter((x) => x !== m) : [...mods, m];
    if (action?.kind === 'key') void studio.setAction(keyAction(action.name, mods));
  }

  function currentTapHold(): Extract<Action, { kind: 'tap-hold' }> {
    if (action?.kind === 'tap-hold') return action;
    const tap = action && action.kind !== 'transparent' ? action : keyAction(studio.selectedKey ?? 'spc');
    return {
      kind: 'tap-hold',
      tap,
      hold: { kind: 'layer-while-held', layer: otherLayers[0] ?? layers[0] ?? 'base' },
      tapMs: 200,
      holdMs: 200,
    };
  }

  function selectTab(t: Tab) {
    tab = t;
    if (t === 'tap-hold' && action?.kind !== 'tap-hold') void studio.setAction(currentTapHold());
  }

  /** WAI-ARIA tabs: arrows move between tabs, Home/End jump. */
  function onTabKey(e: KeyboardEvent, i: number) {
    const n = TABS.length;
    const next =
      e.key === 'ArrowRight' ? (i + 1) % n : e.key === 'ArrowLeft' ? (i - 1 + n) % n : e.key === 'Home' ? 0 : e.key === 'End' ? n - 1 : -1;
    if (next < 0) return;
    e.preventDefault();
    const t = TABS[next]!.id;
    selectTab(t);
    tabEls[t]?.focus();
  }

  const btn =
    'min-h-8 rounded-lg border border-border-strong bg-panel-2 px-3 py-1.5 text-sm hover:border-accent disabled:opacity-50';
  const btnOn = 'min-h-8 rounded-lg border border-accent bg-accent px-3 py-1.5 text-sm font-medium text-accent-fg';
</script>

<aside
  class="flex w-[25rem] shrink-0 flex-col gap-4 overflow-y-auto border-l border-border bg-panel p-5"
  aria-label="Key settings"
  data-tour="panel"
>
  {#if !studio.selectedKey}
    <div class="m-auto max-w-64 space-y-4 text-center text-sm text-muted">
      <p class="text-4xl" aria-hidden="true">⌨</p>
      <h2 class="text-base font-semibold text-fg">Pick a key to change</h2>
      <ol class="space-y-2 text-left">
        <li><b class="text-fg">1.</b> Click a key or mouse button on the left, or press <b>Find a key by pressing it</b>.</li>
        <li><b class="text-fg">2.</b> Choose what it should do here.</li>
        <li><b class="text-fg">3.</b> Click <b>Save &amp; apply</b>.</li>
      </ol>
      <button class="text-accent underline" onclick={() => ui.startTour()}>Show me around</button>
    </div>
  {:else}
    <header class="space-y-2">
      <div class="flex items-start justify-between gap-2">
        <div>
          <p class="text-xs text-muted">
            Layer <b class="text-fg">{studio.activeLayer}</b>
          </p>
          <h2 class="text-xl font-semibold">
            {name}
            {#if ui.advanced}<code class="ml-1 rounded bg-panel-2 px-1.5 py-0.5 font-mono text-xs text-muted">{studio.selectedKey}</code>{/if}
          </h2>
        </div>
        {#if action}
          <button class={btn} onclick={() => studio.setAction(null)}>Reset to normal</button>
        {/if}
      </div>
      <p class="rounded-lg bg-panel-2 px-3 py-2 text-sm" aria-live="polite">{sentence}</p>
    </header>

    <div class="grid grid-cols-4 gap-0.5 rounded-lg bg-panel-2 p-0.5" role="tablist" aria-label="What should this key do">
      {#each TABS as t, i (t.id)}
        <button
          bind:this={tabEls[t.id]}
          id="tab-{t.id}"
          role="tab"
          aria-selected={tab === t.id}
          aria-controls="panel-{t.id}"
          tabindex={tab === t.id ? 0 : -1}
          class="min-h-9 rounded-md px-1 text-xs font-medium {tab === t.id ? 'bg-panel text-fg shadow-sm' : 'text-muted hover:text-fg'}"
          onclick={() => selectTab(t.id)}
          onkeydown={(e) => onTabKey(e, i)}>{t.label}</button
        >
      {/each}
    </div>

    <div id="panel-{tab}" role="tabpanel" aria-labelledby="tab-{tab}" class="space-y-4">
      <p class="text-xs text-muted">{TABS.find((t) => t.id === tab)?.hint}</p>

      {#if tab === 'key'}
        <button
          class="flex w-full items-center justify-between gap-3 rounded-xl border-2 border-dashed border-border-strong p-3 text-left hover:border-accent"
          onclick={() => openPicker('key')}
        >
          <span>
            <span class="block text-xs text-muted">Sends</span>
            <span class="text-base font-semibold">{action?.kind === 'key' ? text(action) : 'Nothing chosen yet'}</span>
          </span>
          <span class="shrink-0 rounded-lg bg-accent px-3 py-1.5 text-sm font-semibold text-accent-fg">Choose key…</span>
        </button>

        <fieldset>
          <legend class="mb-1.5 text-xs text-muted">Hold these together with it (optional)</legend>
          <div class="flex flex-wrap gap-1.5">
            {#each MOD_ORDER as m (m)}
              <button class={mods.includes(m) ? btnOn : btn} aria-pressed={mods.includes(m)} onclick={() => toggleMod(m)}>{MOD_LABEL[m]}</button>
            {/each}
          </div>
        </fieldset>
      {:else if tab === 'tap-hold'}
        {@const th = action?.kind === 'tap-hold' ? action : undefined}
        <div class="grid grid-cols-2 gap-2">
          {#each ['tap', 'hold'] as const as s (s)}
            <button
              class="rounded-xl border-2 p-3 text-left hover:border-accent {slot === s ? 'border-accent' : 'border-border-strong'}"
              onclick={() => openPicker(s)}
              aria-label="When {s === 'tap' ? 'tapped' : 'held'}: {th ? text(th[s]) : 'nothing'}. Change"
            >
              <span class="block text-xs text-muted">When {s === 'tap' ? 'tapped' : 'held'}</span>
              <span class="block text-base font-semibold">{th ? text(th[s]) : '…'}</span>
              <span class="mt-1 block text-xs text-accent underline">Change</span>
            </button>
          {/each}
        </div>
        {#if otherLayers.length}
          <div>
            <p class="mb-1.5 text-xs text-muted">Or make holding it open a layer</p>
            <div class="flex flex-wrap gap-1.5">
              {#each otherLayers as l (l)}
                {@const on = th?.hold.kind === 'layer-while-held' && th.hold.layer === l}
                <button
                  class={on ? btnOn : btn}
                  aria-pressed={on}
                  style:box-shadow={`inset 4px 0 0 ${studio.layerColor(l) ?? 'var(--border-strong)'}`}
                  onclick={() => studio.setAction({ ...currentTapHold(), hold: { kind: 'layer-while-held', layer: l } })}
                  >Hold for {l}</button
                >
              {/each}
            </div>
          </div>
        {/if}
        {#if th && ui.advanced}
          {#each [['tapMs', 'Tap time limit', 'A press shorter than this counts as a tap.'], ['holdMs', 'Hold time', 'Holding at least this long counts as a hold.']] as const as [field, label, help] (field)}
            <label class="block text-sm">
              <span class="flex justify-between"><span>{label}</span><span class="font-mono text-muted">{th[field]} ms</span></span>
              <input
                type="range"
                min="100"
                max="500"
                step="10"
                value={th[field]}
                aria-describedby="help-{field}"
                class="w-full accent-[var(--accent)]"
                onchange={(e) => studio.setAction({ ...currentTapHold(), [field]: Number(e.currentTarget.value) })}
              />
              <span id="help-{field}" class="text-xs text-muted">{help}</span>
            </label>
          {/each}
        {:else if th}
          <p class="text-xs text-muted">Hold time is 200 ms. Switch to Advanced to adjust it.</p>
        {/if}
      {:else if tab === 'layer'}
        <div class="space-y-2">
          {#each otherLayers as l (l)}
            {@const held = action?.kind === 'layer-while-held' && action.layer === l}
            {@const sw = action?.kind === 'layer-switch' && action.layer === l}
            <div
              class="flex items-center justify-between gap-2 rounded-xl border border-border-strong p-2.5"
              style:box-shadow={`inset 4px 0 0 ${studio.layerColor(l) ?? 'var(--border-strong)'}`}
            >
              <span class="pl-2 text-sm font-semibold">{l}</span>
              <span class="flex gap-1.5">
                <button class={held ? btnOn : btn} aria-pressed={held} onclick={() => studio.setAction({ kind: 'layer-while-held', layer: l })}
                  >While held</button
                >
                <button class={sw ? btnOn : btn} aria-pressed={sw} onclick={() => studio.setAction({ kind: 'layer-switch', layer: l })}
                  >Switch to</button
                >
              </span>
            </div>
          {:else}
            <p class="rounded-lg bg-panel-2 p-3 text-sm">
              There is only one layer. Create one with <b>+ New layer</b> on the left first.
            </p>
          {/each}
          <p class="text-xs text-muted"><b>While held</b> works like Shift. <b>Switch to</b> stays until another key switches back.</p>
        </div>
      {:else}
        <div class="flex flex-wrap gap-1.5">
          <button class={action?.kind === 'no-op' ? btnOn : btn} aria-pressed={action?.kind === 'no-op'} onclick={() => studio.setAction({ kind: 'no-op' })}
            >Disable this key</button
          >
          <button class={btn} onclick={() => studio.setAction(null)}>Reset to normal</button>
        </div>
        {#if ui.advanced}
          <label class="block text-sm">
            Custom kanata action
            <textarea
              class="mt-1 h-20 w-full rounded-lg border border-border-strong bg-panel-2 p-2 font-mono text-xs text-fg"
              placeholder="(macro a b c)"
              aria-describedby="raw-help"
              bind:value={raw}
            ></textarea>
            <span id="raw-help" class="text-xs text-muted">Any action from kanata's config guide. Checked before saving.</span>
          </label>
          <button class={btnOn} disabled={!raw.trim()} onclick={() => studio.setAction({ kind: 'raw', text: raw.trim() })}
            >Use custom action</button
          >
        {/if}
      {/if}
    </div>
  {/if}
</aside>
