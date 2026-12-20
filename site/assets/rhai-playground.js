// The script editor on the "Scripts" page.
//
// It uses only the public API of the chart: registerIndicator,
// addIndicator, setInputs, indicators and signals. A script runs when the
// visitor presses Run, never by itself. If a script has an error, the
// chart keeps the last script that worked.
import {createChart} from '../index.js';

/** The ready-made scripts. A link can name one of these with ?example=<id>. */
export const TEMPLATES = {
  average: {
    name: 'Moving average',
    about: 'One line over the candles: the mean of the last closes. Change the length and run it again.',
    code: `// A moving average of the closing price.
indicator("My average");
let length = input("Length", 20, 2, 500);
plot(sma(close, length), "Average", "#ffb454");
`
  },
  rsi: {
    name: 'RSI',
    about: 'A line from 0 to 100 in its own pane. It shows how much of the last moves went up.',
    code: `// Relative strength index, in its own pane from 0 to 100.
indicator("My RSI");
pane(0, 100);
let length = input("Length", 14, 2, 500);

// How far the close moved from one bar to the next.
let step = change(close);
let rise = rma(max(step, 0), length);
let fall = rma(max(-step, 0), length);

plot(pick(above(rise + fall, 0), 100 * rise / (rise + fall), 50), "RSI");
level(70);
level(30);
`
  },
  band: {
    name: 'Custom overlay',
    about: 'Three lines over the candles: a middle line and a band around it that is as wide as the candles are tall.',
    code: `// A band around the typical price: the mean of high, low and close.
indicator("Typical band");
let length = input("Length", 20, 2, 500);
let width = input("Width", 1.5, 0.1, 10);

let typical = (high + low + close) / 3;
let middle = ema(typical, length);
let reach = rma(high - low, length) * width;

plot(middle, "Middle", "#ffb454");
plot(middle + reach, "Upper", "#38bdf8");
plot(middle - reach, "Lower", "#38bdf8");
`
  },
  cross: {
    name: 'Moving average crossover',
    about: 'A signal script. It puts a mark on each bar where the fast average crosses the slow one.',
    code: `// Mark the bars where a fast average crosses a slow one.
strategy("Crossover");
let fast = input("Fast", 10, 2, 200);
let slow = input("Slow", 30, 3, 400);

let a = ema(close, fast);
let b = ema(close, slow);

signal("Cross up", cross_up(a, b));
signal("Cross down", cross_down(a, b));
plot(a, "Fast");
plot(b, "Slow");
`
  },
  breakout: {
    name: 'Breakout',
    about: 'A signal script. It marks a close above the highest high, or below the lowest low, of the bars before it.',
    code: `// Mark closes outside the range of the bars before.
strategy("Breakout");
let length = input("Length", 20, 2, 500);

// [1] takes the value of one bar back, so the bar is compared
// with the range before it and not with itself.
let top = highest(high, length)[1];
let bottom = lowest(low, length)[1];

signal("Above range", above(close, top));
signal("Below range", below(close, bottom));
plot(top, "High");
plot(bottom, "Low");
`
  }
};

const NAME = 'playground';
const $ = id => document.getElementById(id);
const box = $('lab');
if (box) start().catch(error => say('The chart could not start: ' + (error?.message ?? error), true));

function say(text, bad = false) {
  const status = $('lab-status');
  status.textContent = text;
  status.dataset.bad = bad;
}

/** Made-up one-minute candles. The same seed always gives the same candles. */
function candles(count, seed = 587) {
  let state = seed;
  const random = () => (state = state * 16807 % 2147483647) / 2147483647;
  const end = Date.UTC(2026, 0, 5, 12);
  const rows = [];
  let close = 140;
  for (let i = 0; i < count; i++) {
    const open = close;
    close = open + (140 - open) * 0.01 + (random() - 0.5) * 1.6;
    rows.push({time: end - (count - 1 - i) * 60_000, open, high: Math.max(open, close) + random() * 0.4,
      low: Math.min(open, close) - random() * 0.4, close, volume: 100 + Math.round(random() * 800)});
  }
  return {rows, random};
}

async function start() {
  const editor = $('lab-code'), error = $('lab-error'), picker = $('lab-template');
  for (const [id, item] of Object.entries(TEMPLATES)) picker.append(new Option(item.name, id));
  // A link may pick a ready-made script by its id. Code is never read from the address.
  const asked = new URLSearchParams(location.search).get('example');
  let template = Object.hasOwn(TEMPLATES, asked) ? asked : 'average';
  picker.value = template;
  editor.value = TEMPLATES[template].code;
  $('lab-about').textContent = TEMPLATES[template].about;

  say('Starting the chart…');
  const {rows, random} = candles(600);
  const chart = await createChart($('lab-chart'), {
    controls: false,
    forceWebGL: location.search.includes('webgl'),
    theme: {background: 0x0c1017, grid: 0x202935, up: 0x51dec3, down: 0xff7981, crosshair: 0x99aabb, text: 0x99acc4},
    data: rows
  });
  let last = rows[rows.length - 1];
  let lastGood = null, id = null;

  const row = () => chart.indicators().rows.find(item => item.script === NAME);

  /** Put the script on the chart. Throws with a plain message if it can not run. */
  function apply(code) {
    const before = row();
    chart.registerIndicator(NAME, code); // throws and changes nothing if the script is not valid
    // Take the old one off and add it again, so it gets the place and the
    // settings that the new script asks for.
    if (before) chart.removeIndicator(before.id);
    id = chart.addIndicator(NAME);
    if (!row()) throw new Error('The script is valid but the chart could not draw it.');
  }

  function run() {
    const code = editor.value;
    error.hidden = true;
    try {
      apply(code);
      lastGood = code;
      say('The script ran. The chart shows it now.');
    } catch (problem) {
      // Put the last script that worked back, so the chart stays as it was.
      if (lastGood != null) {
        try { apply(lastGood); } catch { /* nothing more to do */ }
      }
      error.textContent = String(problem?.message ?? problem);
      error.hidden = false;
      say(lastGood == null ? 'The script has an error.' : 'The script has an error. The chart still shows the last script that worked.', true);
    }
    settings();
    signals();
  }

  /** One number field for each setting the script declares. */
  function settings() {
    const holder = $('lab-inputs'), now = row();
    holder.replaceChildren();
    for (const [index, input] of (now?.inputs ?? []).entries()) {
      const field = Object.assign(document.createElement('input'), {type: 'number', value: input.value,
        min: input.least, max: input.most, step: input.whole ? 1 : 'any'});
      field.addEventListener('change', () => {
        const values = row().inputs.map(item => item.value);
        values[index] = Number(field.value);
        if (!chart.setInputs(row().id, values)) field.value = row().inputs[index].value;
        signals();
      });
      const label = document.createElement('label');
      label.append(input.name, field);
      holder.append(label);
    }
    $('lab-inputs-none').hidden = !!now?.inputs.length;
  }

  /** The newest signal marks, read the way a host app reads them. */
  function signals() {
    const count = chart.viewport().count;
    const marks = chart.signals(Math.max(0, count - 300), count).filter(mark => mark.id === row()?.id);
    const list = $('lab-signals');
    list.replaceChildren(...marks.slice(-6).reverse().map(mark => {
      const item = document.createElement('li');
      const forming = mark.time === last.time;
      item.textContent = `${new Date(mark.time).toISOString().slice(11, 16)} UTC · ${mark.label} · ${mark.price.toFixed(2)}`
        + (forming ? ' · candle still forming' : '');
      return item;
    }));
    $('lab-signals-count').textContent = marks.length
      ? `${marks.length} marks in the last 300 bars. The newest are listed first.`
      : 'No signal marks. Only a script that starts with strategy(...) makes them.';
  }

  // ---- Buttons ----
  $('lab-run').addEventListener('click', run);
  editor.addEventListener('keydown', event => {
    if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) { event.preventDefault(); run(); }
  });
  $('lab-reset').addEventListener('click', () => {
    editor.value = TEMPLATES[template].code;
    run();
  });
  picker.addEventListener('change', () => {
    template = picker.value;
    editor.value = TEMPLATES[template].code;
    $('lab-about').textContent = TEMPLATES[template].about;
    history.replaceState(null, '', '?example=' + template);
    run();
  });
  async function copy(text, button) {
    const old = button.textContent;
    try {
      await navigator.clipboard.writeText(text);
      button.textContent = 'Copied';
    } catch {
      button.textContent = 'Could not copy';
    }
    setTimeout(() => { button.textContent = old; }, 1500);
  }
  $('lab-copy').addEventListener('click', event => copy(editor.value, event.target));
  $('lab-copy-js').addEventListener('click', event => copy(
    `chart.registerIndicator('my_script', ${JSON.stringify(editor.value)});\nconst id = chart.addIndicator('my_script');\n`, event.target));

  // Live prices, so signals on the newest candle can be seen to come and go.
  let timer = null;
  $('lab-play').addEventListener('click', event => {
    if (timer) {
      clearInterval(timer);
      timer = null;
    } else {
      let updates = 0;
      timer = setInterval(() => {
        const close = last.close + (random() - 0.5) * 0.9;
        last = ++updates % 8 === 0
          ? {time: last.time + 60_000, open: last.close, high: Math.max(last.close, close), low: Math.min(last.close, close), close, volume: 10}
          : {...last, high: Math.max(last.high, close), low: Math.min(last.low, close), close, volume: last.volume + 10};
        chart.update(last);
        signals();
      }, 350);
    }
    event.target.textContent = timer ? 'Stop prices' : 'Start prices';
    event.target.setAttribute('aria-pressed', String(!!timer));
  });

  // On a narrow screen the code and the chart take turns.
  for (const button of document.querySelectorAll('[data-show]')) {
    button.addEventListener('click', () => {
      box.dataset.view = button.dataset.show;
      for (const other of document.querySelectorAll('[data-show]')) other.setAttribute('aria-pressed', String(other === button));
    });
  }

  run();
  // For the automatic tests of this page.
  globalThis.lab = {chart, run, row, TEMPLATES};
}
