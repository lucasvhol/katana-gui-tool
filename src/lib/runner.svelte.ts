import { backend } from './api';
import { studio } from './state.svelte';
import type { KanataInfo, LogLine, RunnerState, Settings } from './types';

const MAX_LOG = 1000;

class Runner {
  state = $state<RunnerState>({
    mode: 'child-process',
    status: { state: 'stopped', reason: null },
    tcpConnected: false,
    activeLayer: null,
    layerNames: [],
  });
  logs = $state<LogLine[]>([]);
  settings = $state<Settings | null>(null);
  kanata = $state<KanataInfo | null>(null);
  busy = $state(false);
  showLogs = $state(false);
  showSettings = $state(false);

  active = $derived(['starting', 'running', 'restarting'].includes(this.state.status.state));

  async init() {
    await backend.onRunnerEvent((e) => {
      switch (e.kind) {
        case 'state':
          this.#setState(e.state);
          break;
        case 'log':
          this.logs = [...this.logs.slice(-(MAX_LOG - 1)), e.line];
          break;
        case 'tap-hold':
          studio.flash(e.key);
          break;
      }
    });
    const snap = await backend.runner();
    this.#setState(snap.state);
    this.logs = snap.logs;
    this.settings = await backend.settings();
    void this.detect();
  }

  #setState(s: RunnerState) {
    const prevLayer = this.state.activeLayer;
    this.state = s;
    // Follow kanata's active layer in the editor.
    if (
      this.settings?.followActiveLayer &&
      s.activeLayer &&
      s.activeLayer !== prevLayer &&
      studio.project?.layers.some((l) => l.name === s.activeLayer)
    ) {
      studio.activeLayer = s.activeLayer;
    }
  }

  async #run(f: () => Promise<unknown>) {
    this.busy = true;
    try {
      await f();
      studio.error = null;
    } catch (e) {
      studio.error = e instanceof Error ? e.message : String(e);
    } finally {
      this.busy = false;
    }
  }

  toggle = () => this.#run(() => (this.active ? backend.stop() : backend.start()));
  reload = () =>
    this.#run(async () => {
      await backend.reload();
      studio.notice = 'kanata reloaded the config';
    });
  changeLayer = (l: string) => this.#run(() => backend.changeLayer(l));

  async detect(path: string | null = this.settings?.kanataPath ?? null) {
    this.kanata = await backend.detectKanata(path);
  }

  async saveSettings(s: Settings) {
    await this.#run(async () => {
      this.settings = await backend.setSettings(s);
      await this.detect();
    });
  }
}

export const runner = new Runner();
