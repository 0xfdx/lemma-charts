// Start Chrome and run one benchmark job in a page. Shared by the full
// runner (run.mjs) and the small check that CI runs (smoke.mjs).
import {chromium} from 'playwright-core';
import {existsSync} from 'node:fs';
import {writeFile} from 'node:fs/promises';
import {inkShare} from './png.mjs';
import {median} from './stats.js';
import {COLORS} from '../adapters/theme.js';

export const chromePath = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find(path => path && existsSync(path));

/** With `software` Chrome draws on the CPU. Use it only where there is no graphics card, like on a CI machine. */
export const launchArgs = opt => opt.software ? ['--enable-unsafe-swiftshader', '--use-angle=swiftshader'] : [];

/** Start a new browser with an empty profile, do the work, close it. */
export async function withBrowser(opt, work) {
  if (!chromePath) throw new Error('Chrome not found. Set CHROME to its path.');
  const browser = await chromium.launch({executablePath: chromePath, headless: !opt.headed, args: launchArgs(opt)});
  try {
    const context = await browser.newContext({viewport: {width: 1280, height: 720}, deviceScaleFactor: opt.dpr ?? 1});
    return await work(browser, context);
  } finally {
    await browser.close().catch(() => {});
  }
}

export function timeout(promise, ms) {
  let timer;
  const limit = new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('timeout')), ms); });
  return Promise.race([promise, limit]).finally(() => clearTimeout(timer));
}

export async function openPage(context, url) {
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', error => errors.push(String(error.message).slice(0, 300)));
  await page.goto(url);
  return {page, errors};
}

/** Look at the picture: did the chart draw candles in both colors? */
export async function picture(page, saveAs) {
  const shot = await page.locator('#chart').screenshot();
  if (saveAs) await writeFile(saveAs, shot);
  const [upShare, downShare] = inkShare(shot, [COLORS.up, COLORS.down]);
  return {upShare, downShare, drawn: upShare > 0.0004 && downShare > 0.0004};
}

/** Run one job from page/harness.js in a new browser and check its picture. */
export async function pageJob(opt, base, job, saveAs) {
  return withBrowser({...opt, dpr: job.config.dpr ?? opt.dpr}, async (browser, context) => {
    const {page, errors} = await openPage(context, base + '/page/run.html');
    await page.waitForFunction(() => window.__ready);
    const config = {...job.config, lib: job.lib, workload: job.workload};
    const result = await timeout(page.evaluate(config => bench.run(config), config), opt.timeoutMs ?? 240_000);
    result.picture = await picture(page, saveAs);
    if (job.workload === 'drawings' && result.canSelect) {
      // A real mouse click on five of the lines. The page times each one.
      const samples = [];
      for (const index of [3, 250, 500, 750, 990]) {
        const point = await page.evaluate(i => bench.armSelection(i), index);
        await page.mouse.click(point.x, point.y);
        samples.push(await timeout(page.evaluate(() => globalThis.__selection), 10_000));
      }
      const busy = samples.map(sample => sample.busyMs);
      result.selectBusyMs = {count: busy.length, median: median(busy), min: Math.min(...busy), max: Math.max(...busy)};
      result.selectTotalMs = {median: median(samples.map(sample => sample.totalMs))};
      result.selected = samples.filter(sample => sample.selected).length;
      result.check.selectionOk = result.selected === samples.length;
      result.check.ok &&= result.check.selectionOk;
    }
    if (errors.length) result.pageErrors = errors;
    return result;
  });
}
