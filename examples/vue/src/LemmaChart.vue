<script setup>
import { onBeforeUnmount, onMounted, useTemplateRef, watch } from 'vue';
import { createChart } from 'lemma-charts';
import { createFeed, INTERVAL_MS, SYMBOLS } from './feed.js';

// One chart for one symbol.
// The `count` event carries the number of loaded candles whenever it changes.
const props = defineProps({ symbol: { type: String, required: true } });
const emit = defineEmits(['count']);

const container = useTemplateRef('container');

// The chart lives in a plain variable, not in ref() or reactive(). Those
// would wrap the chart in a proxy (a stand-in object that watches every
// read and write). The chart does not need that.
let chart = null;
let gone = false;

// Give the chart its data. The chart stops the old feed by itself when it
// gets a new one.
function setFeed(symbol) {
  const { seed, price } = SYMBOLS.find(item => item.id === symbol);
  const onCount = count => emit('count', count);
  chart.setSource(createFeed({ seed, price, onCount })).catch(console.error);
}

// Make the chart when the container is on the page.
onMounted(async () => {
  const made = await createChart(container.value, { intervalMs: INTERVAL_MS });
  // The component can be gone before the chart is ready. Then the chart is
  // not needed.
  if (gone) {
    made.destroy();
    return;
  }
  chart = made;
  setFeed(props.symbol);
});

// Runs when the parent changes the symbol. Before the chart is ready there
// is nothing to do: onMounted reads the newest symbol itself.
watch(() => props.symbol, symbol => {
  if (chart) setFeed(symbol);
});

// Destroy the chart when the component goes away.
onBeforeUnmount(() => {
  gone = true;
  chart?.destroy(); // stops the feed, removes listeners, frees memory
  chart = null;
});
</script>

<template>
  <div class="chart" ref="container"></div>
</template>
