<script lang="ts">
  import { tick } from 'svelte';

  import { TOUR } from '../tour';
  import { ui } from '../ui.svelte';

  const PAD = 8;
  const CARD_W = 360;
  const GAP = 14;

  let index = $state(0);
  let rect = $state<DOMRect | null>(null);
  let card = $state<HTMLDivElement>();
  let cardH = $state(200);
  let vw = $state(1280);
  let vh = $state(800);
  let returnFocus: Element | null = null;

  let step = $derived(TOUR[index]!);
  let last = $derived(index === TOUR.length - 1);

  async function measure() {
    await tick();
    const el = step.target ? document.querySelector<HTMLElement>(`[data-tour="${step.target}"]`) : null;
    if (el) {
      el.scrollIntoView({ block: 'nearest', inline: 'nearest' });
      rect = el.getBoundingClientRect();
    } else {
      rect = null;
    }
    vw = window.innerWidth;
    vh = window.innerHeight;
    await tick();
    if (card) cardH = card.offsetHeight;
    card?.querySelector<HTMLButtonElement>('[data-primary]')?.focus();
  }

  $effect(() => {
    if (ui.tourOpen) {
      returnFocus = document.activeElement;
      index = 0;
    }
  });

  $effect(() => {
    if (!ui.tourOpen) return;
    void index;
    void measure();
    const onResize = () => void measure();
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  });

  function close() {
    ui.finishTour();
    // Return focus where it came from; on first launch that was the page
    // itself, so use the Help button the last step pointed to.
    const back =
      returnFocus instanceof HTMLElement && returnFocus !== document.body
        ? returnFocus
        : document.querySelector<HTMLElement>('[data-tour="help"]');
    back?.focus();
  }

  const go = (i: number) => (index = Math.max(0, Math.min(TOUR.length - 1, i)));
  const next = () => (last ? close() : go(index + 1));

  /** Place the card beside the highlighted area, inside the window. */
  let pos = $derived.by(() => {
    if (!rect) return { left: (vw - CARD_W) / 2, top: Math.max(16, (vh - cardH) / 2) };
    const clampX = (x: number) => Math.min(Math.max(16, x), vw - CARD_W - 16);
    const clampY = (y: number) => Math.min(Math.max(16, y), vh - cardH - 16);
    if (rect.bottom + GAP + cardH < vh) return { left: clampX(rect.left), top: rect.bottom + GAP };
    if (rect.top - GAP - cardH > 0) return { left: clampX(rect.left), top: rect.top - GAP - cardH };
    if (rect.right + GAP + CARD_W < vw) return { left: rect.right + GAP, top: clampY(rect.top) };
    return { left: Math.max(16, rect.left - GAP - CARD_W), top: clampY(rect.top) };
  });

  function onkeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      close();
    } else if (e.key === 'ArrowRight') {
      e.preventDefault();
      next();
    } else if (e.key === 'ArrowLeft') {
      e.preventDefault();
      go(index - 1);
    } else if (e.key === 'Tab' && card) {
      // Keep focus inside the tour card.
      const items = [...card.querySelectorAll<HTMLElement>('button')];
      const first = items[0];
      const lastItem = items.at(-1);
      if (e.shiftKey && document.activeElement === first) {
        e.preventDefault();
        lastItem?.focus();
      } else if (!e.shiftKey && document.activeElement === lastItem) {
        e.preventDefault();
        first?.focus();
      }
    }
    e.stopPropagation();
  }
</script>

{#if ui.tourOpen}
  <!-- Blocks the app while the tour is open; the spotlight is purely visual. -->
  <div class="fixed inset-0 z-40" aria-hidden="true">
    {#if rect}
      <div
        class="spotlight"
        style:left="{rect.left - PAD}px"
        style:top="{rect.top - PAD}px"
        style:width="{rect.width + PAD * 2}px"
        style:height="{rect.height + PAD * 2}px"
      ></div>
    {:else}
      <div class="absolute inset-0 bg-black/60"></div>
    {/if}
  </div>

  <div
    bind:this={card}
    class="fixed z-50 rounded-2xl border border-border-strong bg-panel p-5 text-fg shadow-2xl"
    style:left="{pos.left}px"
    style:top="{pos.top}px"
    style:width="{CARD_W}px"
    role="dialog"
    aria-modal="true"
    aria-labelledby="tour-title"
    aria-describedby="tour-body"
    tabindex="-1"
    {onkeydown}
  >
    <p class="text-xs text-muted">Step {index + 1} of {TOUR.length}</p>
    <h2 id="tour-title" class="mt-1 text-lg font-semibold">{step.title}</h2>
    <p id="tour-body" class="mt-2 text-sm leading-relaxed">{step.body}</p>

    <div class="mt-3 flex gap-1" aria-hidden="true">
      {#each TOUR as _, i (i)}
        <span class="h-1.5 flex-1 rounded-full {i <= index ? 'bg-accent' : 'bg-border'}"></span>
      {/each}
    </div>

    <div class="mt-4 flex items-center gap-2">
      <button class="text-sm text-muted underline hover:text-fg" onclick={close}>{last ? 'Close' : 'Skip tour'}</button>
      <span class="ml-auto"></span>
      {#if index > 0}
        <button class="min-h-9 rounded-lg border border-border-strong px-3 text-sm hover:border-accent" onclick={() => go(index - 1)}
          >Back</button
        >
      {/if}
      <button data-primary class="min-h-9 rounded-lg bg-accent px-4 text-sm font-semibold text-accent-fg" onclick={next}>
        {last ? 'Finish' : index === 0 ? 'Start' : 'Next'}
      </button>
    </div>
  </div>
{/if}

<style>
  .spotlight {
    position: absolute;
    border-radius: 14px;
    box-shadow:
      0 0 0 3px var(--key-selected),
      0 0 0 9999px rgb(0 0 0 / 0.6);
    transition:
      left 200ms ease,
      top 200ms ease,
      width 200ms ease,
      height 200ms ease;
  }
</style>
