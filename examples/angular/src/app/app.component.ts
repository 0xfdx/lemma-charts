import { Component, signal } from '@angular/core';
import { LemmaChartComponent } from './lemma-chart.component';
import { SYMBOLS } from './feed.js';

@Component({
  selector: 'app-root',
  imports: [LemmaChartComponent],
  template: `
    <main>
      <h1>Lemma Charts in Angular</h1>
      <div class="bar">
        <button data-testid="toggle" (click)="shown.set(!shown())">
          {{ shown() ? 'Remove chart' : 'Show chart' }}
        </button>
        <label>
          Symbol
          <select #pick data-testid="symbol" (change)="symbol.set(pick.value)">
            @for (item of symbols; track item.id) {
              <option [selected]="item.id === symbol()">{{ item.id }}</option>
            }
          </select>
        </label>
        <button data-testid="size" (click)="narrow.set(!narrow())">
          {{ narrow() ? 'Full width' : 'Narrow' }}
        </button>
        <span><output data-testid="count">{{ count() }}</output> candles</span>
      </div>
      <div class="frame" [style.width]="narrow() ? '60%' : '100%'">
        @if (shown()) {
          <app-lemma-chart [symbol]="symbol()" (count)="count.set($event)" />
        }
      </div>
    </main>
  `
})
export class AppComponent {
  readonly symbols = SYMBOLS;
  readonly shown = signal(true);
  readonly symbol = signal(SYMBOLS[0].id);
  readonly narrow = signal(false);
  readonly count = signal(0);
}
