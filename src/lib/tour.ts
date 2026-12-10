/** Guided tour steps. `target` matches a `data-tour` attribute in the UI. */
export interface TourStep {
  target?: string;
  title: string;
  body: string;
}

export const TOUR: readonly TourStep[] = [
  {
    title: 'Welcome to Kanata Studio',
    body: 'Kanata changes what your keys and mouse buttons do. Here you set that up by clicking instead of writing config files. This tour takes about a minute.',
  },
  {
    target: 'keyboard',
    title: 'Your keyboard',
    body: 'Click any key to change what it does. Changed keys get a tinted background and a coloured bar. With the keyboard, press Tab to reach it and use the arrow keys to move between keys.',
  },
  {
    target: 'mouse',
    title: 'Mouse buttons too',
    body: 'Side buttons, middle click and the wheel can be changed just like keys.',
  },
  {
    target: 'capture',
    title: 'Find a key by pressing it',
    body: 'Not sure which key is which? Click this, then press the physical key or mouse button.',
  },
  {
    target: 'panel',
    title: 'Choose what it does',
    body: 'Make the selected key send another key or shortcut, do one thing on tap and another on hold, or switch to a layer.',
  },
  {
    target: 'layers',
    title: 'Layers',
    body: 'A layer is like Shift for your whole keyboard. Holding a key can turn on a layer, for example to make IJKL work as arrow keys.',
  },
  {
    target: 'runner',
    title: 'Kanata runs in the background',
    body: 'Start or stop kanata here. The first time, open Settings (the gear) and point it to kanata.exe if it is not found automatically.',
  },
  {
    target: 'save',
    title: 'Save & apply',
    body: 'Checks your setup and makes kanata use it straight away. A setup kanata would reject is never saved. Shortcut: Ctrl+S.',
  },
  {
    target: 'mode',
    title: 'Simple or Advanced',
    body: 'Simple shows the essentials. Advanced adds hold timings, custom kanata actions, logs and the generated config file.',
  },
  {
    target: 'help',
    title: 'That is it',
    body: 'You can replay this tour any time with this button.',
  },
];
