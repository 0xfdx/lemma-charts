import type { Candle, Dispose, Source } from 'lemma-charts';
import { createFeed } from './feed.js';

/** What the page gives to the data source. */
export interface SourceOptions {
  /** The start number of the made-up prices. The same seed gives the same candles. */
  seed: number;
  /** The price that the candles start near. */
  price: number;
  /** Gets the number of loaded candles each time it changes. */
  onCount: (candles: number) => void;
  /** Gets the newest close price each time it changes. */
  onClose: (close: number) => void;
}

/**
 * A typed data source for `chart.setSource()`.
 *
 * The candles still come from the shared feed in `feed.js`. This function
 * only adds the types of the library, and it tells the page the newest
 * close price. In your own app, put your `fetch` code in `load` and your
 * socket code in `subscribe`.
 */
export function createSource({ seed, price, onCount, onClose }: SourceOptions): Source {
  const feed = createFeed({ seed, price, onCount });
  return {
    async load({ signal }: { signal: AbortSignal }): Promise<Candle[]> {
      const candles: Candle[] = await feed.load({ signal });
      // The list can be empty. So `newest` can be missing, and the compiler asks for a check.
      const newest: Candle | undefined = candles.at(-1);
      // `signal.aborted` is true when the chart already has another source.
      // Then this answer is too late and must not change the page.
      if (newest && !signal.aborted) onClose(newest.close);
      return candles;
    },
    subscribe(push: (candle: Candle) => void, { signal }: { signal: AbortSignal }): Dispose {
      // The feed returns a function that stops it. The chart calls that
      // function when it gets another source or when it is destroyed.
      return feed.subscribe((candle: Candle) => {
        push(candle);
        if (!signal.aborted) onClose(candle.close);
      }, { signal });
    }
  };
}
