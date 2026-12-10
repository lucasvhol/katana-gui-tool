<script lang="ts">
  import { runner } from '../runner.svelte';
  import { ui } from '../ui.svelte';
  import type { RunnerMode, Settings } from '../types';

  let dialog = $state<HTMLDialogElement>();
  let draft = $state<Settings | null>(null);
  let args = $state('');

  const MODES: { value: RunnerMode; label: string; help: string }[] = [
    {
      value: 'child-process',
      label: 'Run kanata from this app',
      help: 'Hidden background process. Stops when you quit Kanata Studio.',
    },
    {
      value: 'systemd-user',
      label: 'systemd user service (Linux)',
      help: 'Keeps running after you quit and starts at login on its own.',
    },
    {
      value: 'external',
      label: 'Attach to a kanata I start myself',
      help: 'Only connects to its TCP port. Start kanata with --port matching below.',
    },
  ];

  $effect(() => {
    if (runner.showSettings && runner.settings) {
      // Use a local copy: reading `draft` here would make the effect loop.
      const copy = structuredClone($state.snapshot(runner.settings));
      args = copy.extraArgs.join(' ');
      draft = copy;
      if (dialog && !dialog.open) dialog.showModal();
    } else if (dialog?.open) {
      dialog.close();
    }
  });

  async function save() {
    if (!draft) return;
    draft.extraArgs = args.split(/\s+/).filter(Boolean);
    await runner.saveSettings(draft);
    runner.showSettings = false;
  }

  const field = 'w-full rounded-md border border-border bg-panel-2 px-2 py-1.5 text-sm';
  const toggles = [
    ['startOnLaunch', 'Start kanata when Kanata Studio opens'],
    ['launchAtLogin', 'Open Kanata Studio at login (in the tray)'],
    ['closeToTray', 'Closing the window keeps it in the tray'],
    ['followActiveLayer', 'Show the layer kanata is on while editing'],
  ] as const;
</script>

<dialog
  bind:this={dialog}
  aria-labelledby="settings-title"
  class="m-auto w-[30rem] rounded-2xl border border-border bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/40"
  onclose={() => (runner.showSettings = false)}
>
  {#if draft}
    <form
      class="flex flex-col gap-5 p-5"
      onsubmit={(e) => {
        e.preventDefault();
        void save();
      }}
    >
      <h2 id="settings-title" class="text-base font-semibold">Settings</h2>

      <fieldset class="space-y-2">
        <legend class="mb-1 text-xs font-semibold tracking-wider text-muted uppercase">kanata binary</legend>
        <div class="flex gap-2">
          <input
            class={field}
            placeholder="Search PATH (leave empty)"
            value={draft.kanataPath ?? ''}
            oninput={(e) => draft && (draft.kanataPath = e.currentTarget.value.trim() || null)}
          />
          <button type="button" class="rounded-md border border-border px-3 text-xs hover:border-accent" onclick={() => runner.detect(draft?.kanataPath ?? null)}
            >Check</button
          >
        </div>
        <p class="text-xs {runner.kanata?.path && runner.kanata.version ? 'text-ok' : 'text-err'}">
          {#if runner.kanata?.path && runner.kanata.version}
            ✓ kanata {runner.kanata.version} at {runner.kanata.path}
          {:else if runner.kanata}
            {runner.kanata.error ?? 'not found'}. Download kanata from github.com/jtroo/kanata/releases.
          {/if}
        </p>
      </fieldset>

      <fieldset class="space-y-2">
        <legend class="mb-1 text-xs font-semibold tracking-wider text-muted uppercase">How kanata runs</legend>
        {#each MODES as m (m.value)}
          <label
            class="flex cursor-pointer gap-3 rounded-lg border p-2.5 {draft.mode === m.value ? 'border-accent bg-accent/10' : 'border-border'}"
          >
            <input type="radio" name="mode" class="mt-1 accent-[var(--accent)]" value={m.value} bind:group={draft.mode} />
            <span>
              <span class="block text-sm font-medium">{m.label}</span>
              <span class="block text-xs text-muted">{m.help}</span>
            </span>
          </label>
        {/each}
      </fieldset>

      <div class="grid grid-cols-[7rem_1fr] gap-3">
        <label class="text-xs text-muted">
          TCP port
          <input type="number" min="1024" max="65535" class="{field} mt-1 font-mono" bind:value={draft.port} />
        </label>
        <label class="text-xs text-muted" class:hidden={!ui.advanced}>
          Extra kanata arguments
          <input class="{field} mt-1 font-mono" placeholder="--debug" bind:value={args} />
        </label>
      </div>

      <fieldset class="space-y-2">
        {#each toggles as [key, label] (key)}
          <label class="flex cursor-pointer items-center gap-2 text-sm">
            <input type="checkbox" class="accent-[var(--accent)]" bind:checked={draft[key]} />
            {label}
          </label>
        {/each}
      </fieldset>

      <footer class="flex justify-end gap-2">
        <button type="button" class="rounded-lg border border-border px-3 py-1.5 text-sm" onclick={() => (runner.showSettings = false)}
          >Cancel</button
        >
        <button class="rounded-lg bg-accent px-4 py-1.5 text-sm font-semibold text-accent-fg" disabled={runner.busy}>Save</button>
      </footer>
    </form>
  {/if}
</dialog>
