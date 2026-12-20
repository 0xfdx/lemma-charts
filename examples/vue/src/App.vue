<script setup>
import { ref } from 'vue';
import LemmaChart from './LemmaChart.vue';
import { SYMBOLS } from './feed.js';

const shown = ref(true);
const symbol = ref(SYMBOLS[0].id);
const narrow = ref(false);
const count = ref(0);
</script>

<template>
  <main>
    <h1>Lemma Charts in Vue</h1>
    <div class="bar">
      <button data-testid="toggle" @click="shown = !shown">
        {{ shown ? 'Remove chart' : 'Show chart' }}
      </button>
      <label>
        Symbol
        <select data-testid="symbol" v-model="symbol">
          <option v-for="item in SYMBOLS" :key="item.id">{{ item.id }}</option>
        </select>
      </label>
      <button data-testid="size" @click="narrow = !narrow">
        {{ narrow ? 'Full width' : 'Narrow' }}
      </button>
      <span><output data-testid="count">{{ count }}</output> candles</span>
    </div>
    <div class="frame" :style="{ width: narrow ? '60%' : '100%' }">
      <!-- v-if takes the component off the page. That runs its clean-up. -->
      <LemmaChart v-if="shown" :symbol="symbol" @count="count = $event" />
    </div>
  </main>
</template>
