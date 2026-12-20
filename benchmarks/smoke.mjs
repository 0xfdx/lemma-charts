#!/usr/bin/env node
// A small check for CI. It runs every kind of job once for every library
// with little data. It checks what each chart holds and that it drew
// something. It does not judge speed: times on a shared CI machine jump
// around too much for that.
//
//   node benchmarks/smoke.mjs            use the graphics card
//   node benchmarks/smoke.mjs --software draw on the CPU (for CI)
import assert from 'node:assert/strict';
import {serve} from './server.mjs';
import {pageJob} from './lib/chrome.mjs';
import {candles, checksum} from './lib/data.js';

// The data maker must give the same numbers on every machine.
assert.equal(checksum(candles(1000, 1)), '3715226e', 'the made-up candles changed');

const opt = {software: process.argv.includes('--software'), timeoutMs: 90_000};
const server = await serve();
const base = 'http://127.0.0.1:' + server.address().port;
const libs = ['lemma', 'lightweight', 'echarts'];
const jobs = [
  ['initial', {size: 3000, view: 'recent'}],
  ['initial', {size: 3000, view: 'all'}],
  ['panzoom', {size: 5000, durationMs: 800}],
  ['stream', {size: 3000, rate: 100, durationMs: 1000}],
  ['indicators', {size: 3000, kind: 'sma', updates: 3, decimals: 6}],
  ['indicators', {size: 3000, kind: 'rsi', updates: 3, decimals: 6}],
  ['drawings', {size: 5000, objects: 1000}]
];
let failed = 0;
try {
  for (const [workload, config] of jobs) {
    for (const lib of libs) {
      const name = `${workload} ${lib} ${JSON.stringify(config)}`;
      try {
        const result = await pageJob(opt, base, {workload, lib, config: {seed: 1, ...config}});
        if (result.supported === false) {
          // Only a library without built-in drawings may skip the drawings job.
          assert.ok(workload === 'drawings' && lib === 'lightweight', 'job not supported');
          console.log('skip', name, '(no built-in drawings)');
          continue;
        }
        assert.deepEqual(result.pageErrors ?? [], [], 'the page reported errors');
        assert.ok(result.check.ok, 'the chart does not hold the expected data: ' + JSON.stringify(result.check));
        assert.ok(result.picture.drawn, 'the chart drew no candles: ' + JSON.stringify(result.picture));
        if (workload === 'stream') assert.ok(result.applied > 0 && result.missed <= result.scheduled * 0.5, 'too few updates went in');
        console.log('ok  ', name);
      } catch (error) {
        failed++;
        console.error('FAIL', name, '\n     ', error.message);
      }
    }
  }
} finally {
  server.close();
}
if (failed) {
  console.error(`${failed} benchmark checks failed`);
  process.exit(1);
}
console.log('Benchmark smoke test passed');
