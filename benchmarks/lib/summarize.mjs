// Turn the raw trials into one row for each test setup: the middle value,
// the lowest and the highest of each number, and how many trials worked.
import {median} from './stats.js';

/** The numbers that are kept for each kind of job. A dot goes into a nested value. */
export const METRICS = {
  initial: ['paintMs', 'workMs', 'submitMs', 'frameMs', 'prepareMs', 'createMs'],
  panzoom: ['fps', 'dropped', 'frames', 'unfinishedFrames', 'busyMs.median', 'busyMs.p95', 'busyMs.p99', 'busyMs.max',
    'frameMs.median', 'frameMs.p95', 'frameMs.p99', 'frameMs.max',
    'latencyMs.median', 'latencyMs.p95', 'callMs.median',
    'parts.0.fps', 'parts.1.fps', 'parts.2.fps', 'parts.3.fps',
    'parts.0.busyMs.median', 'parts.1.busyMs.median', 'parts.2.busyMs.median', 'parts.3.busyMs.median',
    'parts.0.busyMs.p95', 'parts.1.busyMs.p95', 'parts.2.busyMs.p95', 'parts.3.busyMs.p95'],
  stream: ['achievedPerSecond', 'applied', 'missed', 'lateOver50ms', 'callMs.median', 'callMs.p99',
    'newestPriceAgeAtFrameMs.median', 'newestPriceAgeAtFrameMs.p95', 'fps', 'dropped',
    'frameMs.p95', 'longTasks'],
  indicators: ['addBusyMs', 'addCallMs', 'addMs', 'updateBusyMs.median', 'updateBusyMs.p95', 'updateCallMs.median'],
  drawings: ['createBusyMs', 'createCallMs', 'createMs', 'redrawBusyMs.median', 'redrawBusyMs.p95', 'pan.fps', 'pan.dropped',
    'pan.busyMs.median', 'pan.busyMs.p95', 'pan.latencyMs.median', 'selectBusyMs.median', 'selectBusyMs.max'],
  memory: ['baseline.heapUsedMb', 'steady.heapUsedMb', 'afterDestroy.heapUsedMb',
    'baseline.backingStoreMb', 'steady.backingStoreMb', 'afterDestroy.backingStoreMb',
    'steady.wasmMb', 'afterDestroy.wasmMb',
    'baseline.rendererRssMb', 'peakRendererRssMb', 'steady.rendererRssMb', 'afterDestroy.rendererRssMb',
    'baseline.gpuRssMb', 'steady.gpuRssMb', 'afterDestroy.gpuRssMb',
    'growth.heapUsedMb', 'growth.rendererRssMb', 'growth.peakRendererRssMb', 'growth.gpuRssMb',
    'left.heapUsedMb', 'left.rendererRssMb'],
  startup: ['libraryTransferredBytes', 'libraryRawBytes', 'libraryRequests', 'libraryLoadedMs', 'chartCreatedMs',
    'firstRenderMs', 'firstPictureMs', 'wasmCompileMs']
};

/** The settings that tell one test setup from another. */
const PARAMS = ['variant', 'dpr', 'size', 'view', 'format', 'rate', 'kind', 'objects', 'cache', 'durationMs'];

const dig = (value, path) => path.split('.').reduce((at, key) => at?.[key], value);
const round = value => Math.round(value * 1000) / 1000;

export function keyOf(trial) {
  return [trial.workload, trial.lib, ...PARAMS.map(name => trial.config?.[name] ?? '')].join('|');
}

export function summarize(trials) {
  const groups = new Map();
  for (const trial of trials) {
    const key = keyOf(trial);
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(trial);
  }
  return [...groups.values()].map(list => {
    const first = list[0], good = list.filter(trial => trial.status === 'ok');
    const params = Object.fromEntries(PARAMS.filter(name => first.config?.[name] != null)
      .map(name => [name, first.config[name]]));
    const statuses = {};
    for (const trial of list) statuses[trial.status] = (statuses[trial.status] ?? 0) + 1;
    const metrics = {};
    for (const path of METRICS[first.workload] ?? []) {
      const values = good.map(trial => dig(trial.result, path)).filter(Number.isFinite);
      // A number that is missing stays missing. It is never written as 0.
      if (values.length) metrics[path] = {median: round(median(values)), min: round(Math.min(...values)), max: round(Math.max(...values)), n: values.length};
    }
    const sample = good[0]?.result;
    return {
      workload: first.workload,
      lib: first.lib,
      library: sample?.library?.name ?? first.lib,
      version: sample?.library?.version ?? null,
      backend: sample?.backend ?? null,
      params,
      trials: list.length,
      ok: good.length,
      status: good.length === list.length ? 'ok' : good.length ? 'partly ok' : Object.keys(statuses).join(', '),
      statuses,
      note: list.find(trial => trial.note)?.note ?? sample?.note ?? null,
      checksOk: good.every(trial => trial.result?.check?.ok !== false),
      // False when the library could not show the bars the job asked for.
      viewReached: good.every(trial => trial.result?.viewReached !== false),
      picturesOk: good.every(trial => trial.result?.picture?.drawn !== false),
      metrics
    };
  });
}

export function toCsv(rows) {
  const cell = value => /[",\n]/.test(String(value)) ? '"' + String(value).replaceAll('"', '""') + '"' : String(value ?? '');
  const lines = [['workload', 'library', 'version', 'backend', ...PARAMS, 'status', 'trials_ok', 'trials',
    'metric', 'median', 'min', 'max'].join(',')];
  for (const row of rows) {
    const head = [row.workload, row.library, row.version, row.backend, ...PARAMS.map(name => row.params[name] ?? ''),
      row.status, row.ok, row.trials];
    const names = Object.keys(row.metrics);
    if (!names.length) lines.push([...head, '', '', '', ''].map(cell).join(','));
    for (const name of names) {
      const m = row.metrics[name];
      lines.push([...head, name, m.median, m.min, m.max].map(cell).join(','));
    }
  }
  return lines.join('\n') + '\n';
}
