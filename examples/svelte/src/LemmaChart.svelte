<script>
  import { createChart } from 'lemma-charts';
  import { createFeed, INTERVAL_MS, SYMBOLS } from './feed.js';

  // One chart for one symbol.
  // `onCount` gets the number of loaded candles whenever it changes.
  let { symbol, onCount } = $props();

  // Svelte puts the `<div>` at the end of this file into `container`.
  let container;
  // `$state.raw` keeps the chart as it is. Plain `$state` would wrap it.
  let chart = $state.raw(null);

  // Make the chart when the component is on the page. Destroy it when the
  // component goes away. This effect reads no state, so it runs only once.
  $effect(() => {
    let gone = false;
    let made;
    createChart(container, { intervalMs: INTERVAL_MS }).then(result => {
      // The component can be gone before the chart is ready. Then the
      // chart is not needed.
      if (gone) {
        result.destroy();
        return;
      }
      made = result;
      chart = result;
    });
    return () => {
      gone = true;
      made?.destroy(); // stops the feed, removes listeners, frees memory
    };
  });

  // Give the chart its data. Runs again when the symbol changes. The chart
  // stops the old feed by itself when it gets a new one.
  $effect(() => {
    if (!chart) return;
    const { seed, price } = SYMBOLS.find(item => item.id === symbol);
    chart.setSource(createFeed({ seed, price, onCount })).catch(console.error);
  });
</script>

<div class="chart" bind:this={container}></div>
