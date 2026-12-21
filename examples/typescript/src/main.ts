import { createChart } from 'lemma-charts';
import type { Chart, Options, Theme } from 'lemma-charts';
import { INTERVAL_MS, SYMBOLS } from './feed.js';
import { lastCloseLine } from './plugin.ts';
import { createSource } from './source.ts';

/**
 * The colours of the chart. Each one is a number like 0xRRGGBB. These are
 * the colours the chart also has when no theme is given, written out so
 * you can change them.
 */
const theme: Theme = {
  background: 0x0b0a14,
  grid: 0x403b6e,
  up: 0x32d28d,
  down: 0xf0485f,
  crosshair: 0x544d84,
  text: 0xa9a5c8,
  hollow: true
};

const options: Options = { intervalMs: INTERVAL_MS, theme };

/** What the page can do with a chart that is on the page. */
interface MountedChart {
  /** Gives the chart the data of another symbol. */
  setSymbol(id: string): void;
  /** Takes the chart off the page and frees all that it used. */
  unmount(): void;
}

/**
 * Puts one chart into `frame`.
 * `onCount` gets the number of loaded candles whenever it changes.
 */
function mountChart(frame: HTMLElement, symbolId: string, onCount: (candles: number) => void): MountedChart {
  const container: HTMLDivElement = document.createElement('div');
  container.className = 'chart';
  frame.append(container);

  const line = lastCloseLine(theme);
  let gone = false;
  let chart: Chart | undefined;
  let wanted: string = symbolId;

  // Give the chart its data. The chart stops the old feed by itself when
  // it gets a new one.
  function load(target: Chart): void {
    // `find` can return nothing. The compiler does not allow `symbol.seed` before this check.
    const symbol = SYMBOLS.find(item => item.id === wanted);
    if (!symbol) return;
    const { seed, price } = symbol;
    target.setSource(createSource({ seed, price, onCount, onClose: line.setClose })).catch(console.error);
  }

  createChart(container, options).then((made: Chart) => {
    // The page can remove the chart before it is ready. Then the chart is not needed.
    if (gone) {
      made.destroy();
      return;
    }
    chart = made;
    made.use(line.plugin);
    load(made);
  }).catch(console.error);

  return {
    setSymbol(id: string): void {
      wanted = id;
      if (chart) load(chart);
    },
    unmount(): void {
      gone = true;
      chart?.destroy(); // stops the feed, runs the clean-up of the plugin, removes listeners, frees memory
      chart = undefined;
      container.remove();
    }
  };
}

// The page: a title, a row of controls and a frame for the chart.

const title: HTMLHeadingElement = document.createElement('h1');
title.textContent = 'Lemma Charts in TypeScript';

const toggle: HTMLButtonElement = document.createElement('button');
toggle.dataset.testid = 'toggle';

const select: HTMLSelectElement = document.createElement('select');
select.dataset.testid = 'symbol';
for (const item of SYMBOLS) select.append(new Option(item.id));
const symbolLabel: HTMLLabelElement = document.createElement('label');
symbolLabel.append('Symbol ', select);

const size: HTMLButtonElement = document.createElement('button');
size.dataset.testid = 'size';

const count: HTMLOutputElement = document.createElement('output');
count.dataset.testid = 'count';
count.textContent = '0';
const candles: HTMLSpanElement = document.createElement('span');
candles.append(count, ' candles');

const bar: HTMLDivElement = document.createElement('div');
bar.className = 'bar';
bar.append(toggle, symbolLabel, size, candles);

const frame: HTMLDivElement = document.createElement('div');
frame.className = 'frame';

const main: HTMLElement = document.createElement('main');
main.append(title, bar, frame);

// What the page shows now.

let mounted: MountedChart | undefined;
let narrow = false;

function showCount(loaded: number): void {
  count.textContent = String(loaded);
}

/** Makes the buttons and the frame match `mounted` and `narrow`. */
function render(): void {
  toggle.textContent = mounted ? 'Remove chart' : 'Show chart';
  size.textContent = narrow ? 'Full width' : 'Narrow';
  frame.style.width = narrow ? '60%' : '100%';
}

toggle.addEventListener('click', () => {
  if (mounted) {
    mounted.unmount();
    mounted = undefined;
  } else {
    mounted = mountChart(frame, select.value, showCount);
  }
  render();
});

select.addEventListener('change', () => mounted?.setSymbol(select.value));

size.addEventListener('click', () => {
  narrow = !narrow;
  render();
});

// `getElementById` can return nothing. The compiler asks for this check.
const root: HTMLElement | null = document.getElementById('root');
if (!root) throw new Error('The page has no element with the id "root".');
root.append(main);

// The chart is shown at the start.
mounted = mountChart(frame, select.value, showCount);
render();
