// The custom element `<lemma-chart symbol="ALPHA">`.
//
// The library comes straight from the installed package. There is no
// bundler and no import map. The package finds its WebAssembly file by
// itself, because that file sits next to the package's script.
import { createChart } from './node_modules/lemma-charts/index.js';
import { createFeed, INTERVAL_MS, SYMBOLS } from './feed.js';

/**
 * One chart for one symbol.
 *
 * The element makes its chart when it is put on a page and destroys it
 * when it is taken off. It fires a `count` event when the number of loaded
 * candles changes. The number is in `event.detail`.
 */
class LemmaChart extends HTMLElement {
  /** The browser calls `attributeChangedCallback` for these attributes. */
  static observedAttributes = ['symbol'];

  /** The chart, when the element is on a page and the chart is ready. */
  #chart = null;
  /** A mark for the current stay on a page. It is `null` while the element is off the page. */
  #stay = null;

  constructor() {
    super();
    // A shadow root is a private part of the page that belongs to this
    // element. Style rules of the page do not apply inside it. `:host` is
    // the element itself. It gets a height, because a chart needs one.
    this.attachShadow({ mode: 'open' }).innerHTML =
      '<style>:host { display: block; height: 440px; } #chart { height: 100%; }</style><div id="chart"></div>';
  }

  /** The element was put on a page: make the chart. */
  connectedCallback() {
    const stay = this.#stay = {};
    createChart(this.shadowRoot.getElementById('chart'), { intervalMs: INTERVAL_MS }).then(chart => {
      // The element can be off the page again before the chart is ready.
      // Then the chart is not needed.
      if (this.#stay !== stay) {
        chart.destroy();
        return;
      }
      this.#chart = chart;
      this.#load();
    });
  }

  /** The element was taken off the page: destroy the chart. */
  disconnectedCallback() {
    this.#stay = null;
    this.#chart?.destroy(); // stops the feed, removes listeners, frees memory
    this.#chart = null;
  }

  /** The `symbol` attribute has a new value: give the chart a new data source. */
  attributeChangedCallback(name, before, now) {
    if (before !== now) this.#load();
  }

  /** Give the chart its data. The chart stops the old feed by itself when it gets a new one. */
  #load() {
    if (!this.#chart) return;
    const { seed, price } = SYMBOLS.find(item => item.id === this.getAttribute('symbol')) ?? SYMBOLS[0];
    const onCount = candles => this.dispatchEvent(new CustomEvent('count', { detail: candles }));
    this.#chart.setSource(createFeed({ seed, price, onCount })).catch(console.error);
  }
}

customElements.define('lemma-chart', LemmaChart);
