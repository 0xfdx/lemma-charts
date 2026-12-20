<script>
  import LemmaChart from './LemmaChart.svelte';
  import { SYMBOLS } from './feed.js';

  let shown = $state(true);
  let symbol = $state(SYMBOLS[0].id);
  let narrow = $state(false);
  let count = $state(0);
</script>

<main>
  <h1>Lemma Charts in Svelte</h1>
  <div class="bar">
    <button data-testid="toggle" onclick={() => (shown = !shown)}>
      {shown ? 'Remove chart' : 'Show chart'}
    </button>
    <label>
      Symbol
      <select data-testid="symbol" bind:value={symbol}>
        {#each SYMBOLS as item (item.id)}
          <option value={item.id}>{item.id}</option>
        {/each}
      </select>
    </label>
    <button data-testid="size" onclick={() => (narrow = !narrow)}>
      {narrow ? 'Full width' : 'Narrow'}
    </button>
    <span><output data-testid="count">{count}</output> candles</span>
  </div>
  <div class="frame" style:width={narrow ? '60%' : '100%'}>
    {#if shown}
      <LemmaChart {symbol} onCount={value => (count = value)} />
    {/if}
  </div>
</main>
