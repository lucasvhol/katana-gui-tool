/** Shared state for the large key picker window. */
class Picker {
  open = $state(false);
  title = $state('Choose a key');
  #onpick: ((key: string) => void) | null = null;

  show(title: string, onpick: (key: string) => void) {
    this.title = title;
    this.#onpick = onpick;
    this.open = true;
  }

  pick(key: string) {
    this.#onpick?.(key);
    this.close();
  }

  close() {
    this.open = false;
    this.#onpick = null;
  }
}

export const picker = new Picker();
