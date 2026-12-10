import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

export type ThemeChoice = 'light' | 'dark' | 'system';
const KEY = 'ks-theme';

function stored(): ThemeChoice {
  try {
    const v = localStorage.getItem(KEY);
    if (v === 'light' || v === 'dark' || v === 'system') return v;
  } catch {
    /* storage can be unavailable */
  }
  return 'system';
}

class Theme {
  choice = $state<ThemeChoice>(stored());
  #systemDark = $state(matchMedia('(prefers-color-scheme: dark)').matches);

  resolved = $derived<'light' | 'dark'>(
    this.choice === 'system' ? (this.#systemDark ? 'dark' : 'light') : this.choice,
  );

  constructor() {
    matchMedia('(prefers-color-scheme: dark)').addEventListener('change', (e) => {
      this.#systemDark = e.matches;
    });
  }

  set(choice: ThemeChoice) {
    const root = document.documentElement;
    root.classList.add('theme-transition');
    this.choice = choice;
    try {
      localStorage.setItem(KEY, choice);
    } catch {
      /* ignore */
    }
    // Keep the native title bar in sync. `null` follows the OS.
    if (isTauri()) void getCurrentWindow().setTheme(choice === 'system' ? null : choice);
    setTimeout(() => root.classList.remove('theme-transition'), 250);
  }

  /** Call once from the root component. */
  apply() {
    $effect(() => {
      document.documentElement.dataset.theme = this.resolved;
    });
  }
}

export const theme = new Theme();
