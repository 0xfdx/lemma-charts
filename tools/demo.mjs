// Record the short demo clip for the README from the real playground.
//
//   node tools/demo.mjs
//
// It opens the playground in Chrome, starts the made-up price feed, zooms,
// draws a trend line, adds an indicator and switches the timeframe. Chrome
// sends a picture of the page each time it changes. ffmpeg then makes
// three files from those pictures:
//
//   docs/demo.gif         the moving picture for the README
//   docs/demo-still.png   one frame, shown to people who ask for less motion
//   docs/launch/media/demo.mp4   the same clip as a video file for posts
//
// You need ffmpeg on your PATH and a built library (npm run build).
import {chromium} from 'playwright-core';
import {execFileSync} from 'node:child_process';
import {existsSync} from 'node:fs';
import {mkdir, mkdtemp, rm, stat, writeFile} from 'node:fs/promises';
import {once} from 'node:events';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {serve} from './serve.mjs';

const WIDTH = 960, HEIGHT = 600;
const executablePath = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome', '/usr/bin/chromium'].find(path => path && existsSync(path));
const work = await mkdtemp(join(tmpdir(), 'lemma-demo-'));
const server = serve();
await once(server, 'listening');
const browser = await chromium.launch({executablePath});
const frames = [];
try {
  const context = await browser.newContext({viewport: {width: WIDTH, height: HEIGHT}, deviceScaleFactor: 1});
  // A recorded page shows no mouse pointer. This draws one that follows the mouse.
  await context.addInitScript(() => {
    addEventListener('DOMContentLoaded', () => {
      const dot = document.createElement('div');
      dot.style.cssText = 'position:fixed;z-index:99999;width:16px;height:16px;margin:-8px 0 0 -8px;border-radius:50%;'
        + 'background:#ffffffcc;border:2px solid #0b0a14;pointer-events:none;left:-40px;top:-40px;transition:transform .12s';
      document.body.append(dot);
      addEventListener('mousemove', event => { dot.style.left = event.clientX + 'px'; dot.style.top = event.clientY + 'px'; }, true);
      addEventListener('mousedown', () => { dot.style.transform = 'scale(.6)'; }, true);
      addEventListener('mouseup', () => { dot.style.transform = ''; }, true);
    });
  });
  const page = await context.newPage();
  await page.goto(`http://127.0.0.1:${server.address().port}/playground/`);
  await page.waitForFunction(() => window.demo?.viewport().count === 91000);
  const pause = ms => page.waitForTimeout(ms);
  // Ask Chrome for a picture of the page each time it changes, with its time.
  const session = await context.newCDPSession(page);
  const saving = [];
  session.on('Page.screencastFrame', event => {
    const file = join(work, `frame-${String(frames.length).padStart(5, '0')}.png`);
    frames.push({file, time: event.metadata.timestamp});
    saving.push(writeFile(file, Buffer.from(event.data, 'base64')));
    session.send('Page.screencastFrameAck', {sessionId: event.sessionId}).catch(() => {});
  });
  await session.send('Page.startScreencast', {format: 'png', everyNthFrame: 1});
  const box = await page.locator('div[aria-label="Candlestick chart"]').boundingBox();
  const at = (x, y) => [box.x + box.width * x, box.y + box.height * y];
  const glide = async (x, y) => { await page.mouse.move(...at(x, y), {steps: 18}); await pause(120); };
  const press = async selector => {
    const target = await page.locator(selector).first().boundingBox();
    await page.mouse.move(target.x + target.width / 2, target.y + target.height / 2, {steps: 16});
    await pause(150);
    await page.mouse.down();
    await pause(80);
    await page.mouse.up();
    await pause(350);
  };

  await pause(700);
  // 1. Live prices.
  await press('#stream');
  await glide(0.6, 0.45);
  await pause(1600);
  // 2. Zoom out with the wheel, then back in a little.
  for (let i = 0; i < 9; i++) { await page.mouse.wheel(0, 70); await pause(60); }
  await pause(500);
  for (let i = 0; i < 4; i++) { await page.mouse.wheel(0, -70); await pause(60); }
  await pause(500);
  // 3. Draw a trend line.
  await press('#draw-tools-toggle');
  await press('[data-draw="1"]');
  await glide(0.3, 0.66);
  await page.mouse.down(); await pause(60); await page.mouse.up();
  await glide(0.72, 0.32);
  await page.mouse.down(); await pause(60); await page.mouse.up();
  await pause(500);
  await page.keyboard.press('Escape');
  await pause(300);
  // 4. Add an indicator.
  await press('#studies');
  const rsi = page.getByText('+ RSI', {exact: false}).first();
  const target = await rsi.boundingBox();
  await page.mouse.move(target.x + 30, target.y + target.height / 2, {steps: 14});
  await pause(200);
  await rsi.click(); // the list closes by itself after a pick
  await pause(1100);
  // 5. Another timeframe.
  await press('#periods button[value="900000"]');
  await glide(0.55, 0.4);
  await pause(1500);
  await session.send('Page.stopScreencast');
  await Promise.all(saving);
  await context.close();
} finally {
  await browser.close();
  server.close();
}

// A list for ffmpeg: each picture and how long it stays on screen.
const list = join(work, 'frames.txt');
// Chrome sometimes stamps two pictures in the wrong order. A picture stays for one screen refresh at least.
const lines = frames.map((frame, i) => `file '${frame.file}'\nduration ${Math.max(1 / 60, (frames[i + 1]?.time ?? frame.time + 0.5) - frame.time).toFixed(4)}`);
await writeFile(list, lines.join('\n') + `\nfile '${frames.at(-1).file}'\n`);
const ffmpeg = (...args) => execFileSync('ffmpeg', ['-y', '-loglevel', 'error', ...args], {stdio: ['ignore', 'inherit', 'inherit']});
const input = ['-f', 'concat', '-safe', '0', '-i', list];
await mkdir('docs/launch/media', {recursive: true});
// A GIF has at most 256 colors. The chart has few colors, so a palette
// made from the clip itself keeps it sharp and small.
ffmpeg(...input, '-vf', 'fps=10,scale=760:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=96:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle',
  '-loop', '0', 'docs/demo.gif');
ffmpeg(...input, '-vf', 'fps=30,scale=960:-2:flags=lanczos', '-c:v', 'libx264', '-pix_fmt', 'yuv420p',
  '-crf', '24', '-preset', 'slow', '-movflags', '+faststart', '-an', 'docs/launch/media/demo.mp4');
// The still: the last picture, when the line, the indicator and the new timeframe are all on screen.
ffmpeg('-i', frames.at(-1).file, '-vf', 'scale=760:-2:flags=lanczos', '-update', '1', 'docs/demo-still.png');
await rm(work, {recursive: true, force: true});
for (const file of ['docs/demo.gif', 'docs/demo-still.png', 'docs/launch/media/demo.mp4']) {
  console.log(file, Math.round((await stat(file)).size / 1024) + ' kB');
}
