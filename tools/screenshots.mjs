// Reproduce the README gallery with the same generated dataset as the demo.
import { chromium } from 'playwright-core';
import { existsSync } from 'node:fs';
import { once } from 'node:events';
import { serve } from './serve.mjs';

const executablePath = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome', '/usr/bin/chromium'].find(p => p && existsSync(p));
const browser = await chromium.launch({ executablePath, args:['--enable-unsafe-swiftshader','--use-angle=swiftshader'] });
const server = serve();
try {
  await once(server, 'listening');
  for (const [name,width,height,indicators] of [
    ['playground',1200,630,['sma','volume']],
    ['indicators',1080,750,['bollinger','rsi','macd']],
    ['mobile',390,820,['ema','volume','rsi']],
    ['fibonacci',1080,660,['ema']]
  ]) {
    const mobile = width < 500;
    const page = await browser.newPage({viewport:{width,height},hasTouch:mobile,deviceScaleFactor:mobile?2:1});
    await page.goto('http://127.0.0.1:'+server.address().port+'/?webgl');
    await page.waitForFunction(()=>window.demo?.viewport().count===1000);
    if (indicators.includes('sma')) await page.click('#average');
    await page.evaluate(names=>{
      for (const key of names) if (key!=='sma' && demo.addIndicator(key)==null) throw Error(key);
    },indicators);
    await page.waitForTimeout(350);
    const box = await page.locator('main').boundingBox();
    const view = await page.evaluate(()=>demo.viewport());
    async function draw(id, points) {
      await page.selectOption('#tool',String(id));
      for (const [x,y] of points) await page.mouse.click(box.x+view.width*x, box.y+view.height*y);
      await page.keyboard.press('Escape');
    }
    if (name==='playground') await draw(39,[[.31,.735],[.89,.245],[.31,.54]]);
    if (name==='fibonacci') await draw(10,[[.075,.784],[.844,.076]]);
    await page.mouse.move(0,0);
    await page.evaluate(()=>document.activeElement.blur());
    await page.waitForTimeout(400);
    await page.screenshot({path:'docs/'+name+'.png'});
    await page.close();
  }
} finally {
  server.close();
  await browser.close();
}
