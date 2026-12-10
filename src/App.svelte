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
  import { codeToName, mouseButtonToName, wheelToName } from './lib/keys';
  import { LAYOUTS } from './lib/layout';
  import { runner } from './lib/runner.svelte';
  import { studio } from './lib/state.svelte';
  import { summarize, type KeySummary } from './lib/summary';
  import { theme } from './lib/theme.svelte';

  theme.apply();
  onMount(async () => {
    await studio.load();
    await runner.init();
  });

  let layouts = $derived((studio.project?.layouts ?? []).map((id) => LAYOUTS.get(id)).filter((l) => l !== undefined));

  const summary = (key: string): KeySummary =>
    studio.project ? summarize(studio.project, studio.activeLayer, key) : { main: key, kind: 'default' };

  const accentFor = (s: KeySummary) => (s.layer ? studio.layerColor(s.layer) : undefined);

  const select = (key: string) => (studio.selectedKey = studio.selectedKey === key ? null : key);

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

<div class="flex h-full flex-col">
  <header class="flex h-12 shrink-0 items-center gap-3 border-b border-border bg-panel px-4">
    <div class="flex items-center gap-2">
      <span class="grid size-7 place-items-center rounded-lg bg-accent text-sm font-bold text-accent-fg">K</span>
      <h1 class="text-sm font-semibold">Kanata Studio</h1>
    </div>

    <button
      class="ml-4 rounded-lg border px-3 py-1 text-xs font-medium transition-colors {studio.capturing
        ? 'animate-pulse border-accent bg-accent text-accent-fg'
        : 'border-border bg-panel-2 hover:border-accent'}"
      onclick={() => (studio.capturing = !studio.capturing)}
      title="Press any key or mouse button to select it (Esc cancels)"
    >
      {studio.capturing ? 'Press a key or button…' : '◎ Press to select'}
    </button>

    <div class="ml-auto flex items-center gap-3">
      <RunnerControl />
      <span class="h-5 w-px bg-border"></span>
      <ThemeToggle />
      <button class="rounded-lg border border-border px-3 py-1 text-xs hover:border-accent" onclick={() => studio.reset()}>
        Reset
      </button>
      <button
        class="rounded-lg bg-accent px-3 py-1 text-xs font-semibold text-accent-fg disabled:opacity-50"
        disabled={!studio.native || !!studio.problem}
        title={studio.native ? 'Save and apply to kanata (Ctrl+S)' : 'Saving needs the desktop app'}
        onclick={() => studio.save()}
      >
        Save
      </button>
    </div>
  </header>

  <div class="flex min-h-0 flex-1">
    <LayerSidebar />

    <main class="flex min-w-0 flex-1 flex-col gap-4 overflow-auto p-5">
      <nav class="flex gap-1" aria-label="Layer tabs">
        {#each studio.project?.layers ?? [] as l (l.name)}
          <button
            class="rounded-t-lg border-b-2 px-3 py-1.5 text-sm font-medium {studio.activeLayer === l.name
              ? 'text-fg'
              : 'border-transparent text-muted hover:text-fg'}"
            style:border-color={studio.activeLayer === l.name ? (l.color ?? 'var(--accent)') : undefined}
            onclick={() => (studio.activeLayer = l.name)}>{l.name}</button
          >
        {/each}
      </nav>

      {#each layouts as layout (layout.id)}
        <section class="rounded-2xl border border-border bg-panel p-4 shadow-sm">
          <h3 class="mb-3 text-[11px] font-semibold tracking-wider text-muted uppercase">{layout.name}</h3>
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

      {#if studio.showKbd}
        <KbdPreview />
      {/if}
    </main>

    <ActionPanel />
  </div>

  {#if runner.showLogs}
    <LogDrawer />
  {/if}
  <StatusBar />
</div>

<SettingsDialog />
<KeyPickerDialog />
