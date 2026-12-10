/**
 * App-wide UI preferences and the screen reader announcer.
 * Stored in localStorage: they are per-device conveniences, not project data.
 */

export type Mode = 'simple' | 'advanced';

const KEY = 'ks-ui';

interface Stored {
  mode: Mode;
  tourDone: boolean;
}

function load(): Stored {
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) {
      const v = JSON.parse(raw) as Partial<Stored>;
      return { mode: v.mode === 'advanced' ? 'advanced' : 'simple', tourDone: v.tourDone === true };
    }
  } catch {
    /* storage unavailable or corrupt: use defaults */
  }
  return { mode: 'simple', tourDone: false };
}

class Ui {
  #initial = load();
  /** Simple mode hides raw actions, timings, logs and the .kbd view. */
  mode = $state<Mode>(this.#initial.mode);
  tourDone = $state(this.#initial.tourDone);
  tourOpen = $state(false);
  /** Latest polite announcement for screen readers. */
  message = $state('');

  advanced = $derived(this.mode === 'advanced');

  #save() {
    try {
      localStorage.setItem(KEY, JSON.stringify({ mode: this.mode, tourDone: this.tourDone }));
    } catch {
      /* ignore */
    }
  }

  setMode(mode: Mode) {
    this.mode = mode;
    this.#save();
    this.announce(mode === 'simple' ? 'Simple mode' : 'Advanced mode');
  }

  startTour() {
    this.tourOpen = true;
  }

  finishTour() {
    this.tourOpen = false;
    this.tourDone = true;
    this.#save();
  }

  /** Say something to screen reader users without moving focus. */
  announce(text: string) {
    // Clearing first makes repeated identical messages announce again.
    this.message = '';
    queueMicrotask(() => (this.message = text));
  }
}

export const ui = new Ui();
