import {
  afterNextRender, Component, DestroyRef, effect, ElementRef, inject, input, output, signal, viewChild
} from '@angular/core';
import { createChart, type Chart } from 'lemma-charts';
import { createFeed, INTERVAL_MS, SYMBOLS } from './feed.js';

/**
 * One chart for one symbol.
 * `count` sends the number of loaded candles whenever it changes.
 */
@Component({
  selector: 'app-lemma-chart',
  template: '<div #container class="chart"></div>',
  // The chart fills its container, so this element needs a height too.
  styles: ':host { display: block; height: 100%; }'
})
export class LemmaChartComponent {
  readonly symbol = input.required<string>();
  readonly count = output<number>();

  private readonly container = viewChild.required<ElementRef<HTMLElement>>('container');
  private readonly chart = signal<Chart | null>(null);

  constructor() {
    let gone = false;

    // Make the chart once, and only in the browser. A server has no canvas,
    // so the chart can not start there. `afterNextRender` never runs on a server.
    afterNextRender(() => {
      // Angular does not copy the WebAssembly file of the package by itself.
      // `angular.json` copies it next to `index.html`. This is its address.
      const wasm = new URL('lemma_charts_bg.wasm', document.baseURI);
      createChart(this.container().nativeElement, { intervalMs: INTERVAL_MS, wasm }).then(made => {
        // The component can be gone before the chart is ready. Then the
        // chart is not needed.
        if (gone) made.destroy();
        else this.chart.set(made);
      });
    });

    // Destroy the chart when the component goes away.
    inject(DestroyRef).onDestroy(() => {
      gone = true;
      this.chart()?.destroy(); // stops the feed, removes listeners, frees memory
    });

    // Give the chart its data. Runs again when the symbol changes. The chart
    // stops the old feed by itself when it gets a new one.
    effect(() => {
      const chart = this.chart();
      if (!chart) return;
      const { seed, price } = SYMBOLS.find(item => item.id === this.symbol()) ?? SYMBOLS[0];
      const feed = createFeed({ seed, price, onCount: candles => this.count.emit(candles) });
      chart.setSource(feed).catch(console.error);
    });
  }
}
