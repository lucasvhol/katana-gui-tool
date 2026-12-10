<script lang="ts">
  import { onMount } from 'svelte';

  import ActionPanel from './lib/components/ActionPanel.svelte';
  import KbdPreview from './lib/components/KbdPreview.svelte';
  import KeyPickerDialog from './lib/components/KeyPickerDialog.svelte';
  import Keyboard from './lib/components/Keyboard.svelte';
  import LayerSidebar from './lib/components/LayerSidebar.svelte';
  import LogDrawer from './lib/components/LogDrawer.svelte';
  import Mouse from './lib/components/Mouse.svelte';
  import RunnerControl from './lib/components/RunnerControl.svelte';
  import SettingsDialog from './lib/components/SettingsDialog.svelte';
  import StatusBar from './lib/components/StatusBar.svelte';
  import ThemeToggle from './lib/components/ThemeToggle.svelte';
  import Tour from './lib/components/Tour.svelte';
  import { codeToName, keyLabel, mouseButtonToName, wheelToName } from './lib/keys';
  import { LAYOUTS } from './lib/layout';
  import { runner } from './lib/runner.svelte';
  import { studio } from './lib/state.svelte';
  import { summarize, type KeySummary } from './lib/summary';
  import { theme } from './lib/theme.svelte';
  import { ui } from './lib/ui.svelte';

  theme.apply();
  onMount(async () => {
    await studio.load();
    await runner.init();
    // First launch: show the guided tour once.
    if (!ui.tourDone) ui.startTour();
  });

  let isBase = $derived(studio.project?.layers[0]?.name === studio.activeLayer);

  function resetProject() {
    if (confirm('Reset every layer and key to the starter configuration? This cannot be undone.')) {
      void studio.reset();
      ui.announce('Configuration reset');
    }
  }

  let layouts = $derived((studio.project?.layouts ?? []).map((id) => LAYOUTS.get(id)).filter((l) => l !== undefined));

  const summary = (key: string): KeySummary =>
    studio.project ? summarize(studio.project, studio.activeLayer, key) : { main: key, kind: 'default' };

  const accentFor = (s: KeySummary) => (s.layer ? studio.layerColor(s.layer) : undefined);

  const select = (key: string) => {
    studio.selectedKey = studio.selectedKey === key ? null : key;
    if (studio.selectedKey) ui.announce(`${keyLabel(key)} selected. Choose what it does in Key settings.`);
  };

  /** True while typing in a form field, where key presses must not be stolen. */
  const typing = (e: Event) => e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement;

  function onkeydown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.code === 'KeyS') {
      e.preventDefault();
      if (studio.native && !studio.problem) void studio.save();
      return;
    }
    if (typing(e) && !studio.capturing) return;
    const name = codeToName(e.code);
    if (!name) return;
    if (studio.capturing) e.preventDefault();
    if (e.key === 'Escape' && studio.capturing) {
      studio.capturing = false;
      return;
    }
    studio.press(name);
  }

  function onkeyup(e: KeyboardEvent) {
    const name = codeToName(e.code);
    if (name) studio.release(name);
  }

  function onpointerdown(e: PointerEvent) {
    const name = mouseButtonToName(e.button);
    if (!name) return;
    // Only left-click is ordinary UI interaction; the others are captured.
    if (studio.capturing || e.button !== 0) {
      e.preventDefault();
      studio.press(name);
    } else {
      studio.pressed = new Set(studio.pressed).add(name);
    }
  }

  function onpointerup(e: PointerEvent) {
    const name = mouseButtonToName(e.button);
    if (name) studio.release(name);
    // Stop back/forward buttons from navigating the webview.
    if (e.button === 3 || e.button === 4) e.preventDefault();
  }

  function onwheel(e: WheelEvent) {
    if (!studio.capturing) return;
    e.preventDefault();
    const name = wheelToName(e);
    if (name) studio.flash(name);
  }
</script>

<svelte:window
  {onkeydown}
  {onkeyup}
  {onpointerdown}
  {onpointerup}
  onblur={() => (studio.pressed = new Set())}
/>
<svelte:document onwheel={onwheel} />

<a
  href="#keyboard"
  class="sr-only z-50 rounded-lg bg-accent px-3 py-2 text-sm font-semibold text-accent-fg focus:not-sr-only focus:fixed focus:top-2 focus:left-2"
  onclick={(e) => {
    e.preventDefault();
    document.querySelector<SVGGElement>('#keyboard [data-key][tabindex="0"]')?.focus();
  }}>Skip to keyboard</a
>

<div class="flex h-full flex-col">
  <header class="flex h-14 shrink-0 items-center gap-3 border-b border-border bg-panel px-4">
    <div class="flex items-center gap-2">
      <span class="grid size-8 place-items-center rounded-lg bg-accent text-sm font-bold text-accent-fg" aria-hidden="true">K</span>
      <h1 class="text-sm font-semibold">Kanata Studio</h1>
    </div>

    <button
      data-tour="capture"
      class="ml-4 rounded-lg border px-3 py-1.5 text-sm font-medium transition-colors {studio.capturing
        ? 'animate-pulse border-accent bg-accent text-accent-fg'
        : 'border-border-strong bg-panel-2 hover:border-accent'}"
      aria-pressed={studio.capturing}
      onclick={() => {
        studio.capturing = !studio.capturing;
        if (studio.capturing) ui.announce('Press the key or mouse button you want to change. Escape cancels.');
      }}
      title="Press any key or mouse button to select it (Esc cancels)"
    >
      {studio.capturing ? 'Press a key or button…' : '◎ Find a key by pressing it'}
    </button>

    <div class="ml-auto flex items-center gap-3">
      <div data-tour="runner"><RunnerControl /></div>
      <span class="h-6 w-px bg-border" aria-hidden="true"></span>
      <div class="flex rounded-lg border border-border bg-panel-2 p-0.5" role="radiogroup" aria-label="Interface mode" data-tour="mode">
        {#each [['simple', 'Simple'], ['advanced', 'Advanced']] as const as [value, label] (value)}
          <button
            role="radio"
            aria-checked={ui.mode === value}
            class="rounded-md px-2.5 py-1 text-xs font-medium {ui.mode === value ? 'bg-panel text-fg shadow-sm' : 'text-muted hover:text-fg'}"
            onclick={() => ui.setMode(value)}>{label}</button
          >
        {/each}
      </div>
      <ThemeToggle />
      {#if ui.advanced}
        <button class="rounded-lg border border-border-strong px-3 py-1.5 text-xs hover:border-err hover:text-err" onclick={resetProject}>
          Reset all
        </button>
      {/if}
      <button
        data-tour="help"
        class="grid size-8 place-items-center rounded-full border border-border-strong text-sm font-semibold hover:border-accent"
        aria-label="Show the guided tour"
        title="Guided tour"
        onclick={() => ui.startTour()}>?</button
      >
      <button
        data-tour="save"
        class="rounded-lg bg-accent px-4 py-1.5 text-sm font-semibold text-accent-fg disabled:opacity-50"
        disabled={!studio.native || !!studio.problem}
        title={studio.native ? 'Save and apply to kanata (Ctrl+S)' : 'Saving needs the desktop app'}
        onclick={() => studio.save()}
      >
        Save &amp; apply
      </button>
    </div>
  </header>

  <div class="flex min-h-0 flex-1">
    <LayerSidebar />

    <main class="flex min-w-0 flex-1 flex-col gap-4 overflow-auto p-5" aria-label="Keyboard and mouse">
      <nav class="flex gap-1" aria-label="Layers to edit">
        {#each studio.project?.layers ?? [] as l (l.name)}
          <button
            class="rounded-t-lg border-b-2 px-3 py-1.5 text-sm font-medium {studio.activeLayer === l.name
              ? 'text-fg'
              : 'border-transparent text-muted hover:text-fg'}"
            style:border-color={studio.activeLayer === l.name ? (l.color ?? 'var(--accent)') : undefined}
            aria-current={studio.activeLayer === l.name ? 'true' : undefined}
            onclick={() => (studio.activeLayer = l.name)}>{l.name}</button
          >
        {/each}
      </nav>

      <div class="flex flex-wrap items-center justify-between gap-3">
        <p class="text-sm text-muted">
          {#if isBase}
            <b class="text-fg">{studio.activeLayer}</b> is what your keys do normally. Click a key to change it.
          {:else}
            <b class="text-fg">{studio.activeLayer}</b> is only active while you hold or switch to it. Dashed keys keep their
            normal behaviour.
          {/if}
        </p>
        <ul class="flex flex-wrap gap-3 text-xs text-muted" aria-label="Key legend">
          <li class="flex items-center gap-1.5"><span class="legend-swatch changed"></span>Changed</li>
          {#if !isBase}<li class="flex items-center gap-1.5"><span class="legend-swatch inherited"></span>Normal (inherited)</li>{/if}
          <li class="flex items-center gap-1.5"><span class="legend-swatch selected"></span>Selected</li>
          <li class="flex items-center gap-1.5"><span class="legend-swatch pressed"></span>Being pressed</li>
        </ul>
      </div>

      {#each layouts as layout (layout.id)}
        <section
          class="rounded-2xl border border-border bg-panel p-4 shadow-sm"
          aria-labelledby="layout-{layout.id}"
          data-tour={layout.kind === 'keyboard' ? 'keyboard' : 'mouse'}
          id={layout.kind === 'keyboard' ? 'keyboard' : undefined}
        >
          <h2 id="layout-{layout.id}" class="mb-3 text-xs font-semibold tracking-wider text-muted uppercase">{layout.name}</h2>
          {#if layout.kind === 'keyboard'}
            <Keyboard
              {layout}
              summarize={summary}
              {accentFor}
              selected={studio.selectedKey}
              pressed={studio.pressed}
              onselect={select}
            />
          {:else}
            <div class="max-w-md">
              <Mouse summarize={summary} {accentFor} selected={studio.selectedKey} pressed={studio.pressed} onselect={select} />
            </div>
          {/if}
        </section>
      {/each}

      {#if studio.showKbd && ui.advanced}
        <KbdPreview />
      {/if}
    </main>

    <ActionPanel />
  </div>

  {#if runner.showLogs && ui.advanced}
    <LogDrawer />
  {/if}
  <StatusBar />
</div>

<div class="sr-only" role="status" aria-live="polite">{ui.message}</div>

<SettingsDialog />
<Tour />
<KeyPickerDialog />

<style>
  .legend-swatch {
    display: inline-block;
    width: 1.1rem;
    height: 0.8rem;
    border-radius: 3px;
    border: 1px solid var(--key-side);
    background: var(--key-top);
  }
  .legend-swatch.changed {
    background: var(--key-changed);
    box-shadow: inset 0 -3px 0 var(--accent);
  }
  .legend-swatch.inherited {
    border: 1.5px dashed var(--key-transparent);
  }
  .legend-swatch.selected {
    border: 2px solid var(--key-selected);
  }
  .legend-swatch.pressed {
    background: var(--key-pressed);
  }
</style>
