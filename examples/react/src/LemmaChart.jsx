import { useEffect, useRef, useState } from 'react';
import { createChart } from 'lemma-charts';
import { createFeed, INTERVAL_MS, SYMBOLS } from './feed.js';

/**
 * One chart for one symbol.
 * `onCount` gets the number of loaded candles whenever it changes.
 */
export default function LemmaChart({ symbol, onCount }) {
  const container = useRef(null);
  const [chart, setChart] = useState(null);

  // Make the chart once. Destroy it when the component goes away.
  useEffect(() => {
    let gone = false;
    let made;
    createChart(container.current, { intervalMs: INTERVAL_MS }).then(result => {
      // The component can be gone before the chart is ready. Strict Mode
      // does this on purpose in development. Then the chart is not needed.
      if (gone) {
        result.destroy();
        return;
      }
      made = result;
      setChart(result);
    });
    return () => {
      gone = true;
      made?.destroy(); // stops the feed, removes listeners, frees memory
      setChart(null);
    };
  }, []);

  // Give the chart its data. Runs again when the symbol changes. The chart
  // stops the old feed by itself when it gets a new one.
  useEffect(() => {
    if (!chart) return;
    const { seed, price } = SYMBOLS.find(item => item.id === symbol);
    chart.setSource(createFeed({ seed, price, onCount })).catch(console.error);
  }, [chart, symbol, onCount]);

  return <div className="chart" ref={container} />;
}
