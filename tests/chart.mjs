import { chromium } from 'playwright-core';
import { existsSync } from 'node:fs';
import { once } from 'node:events';
import assert from 'node:assert/strict';
import { serve } from '../tools/serve.mjs';

const executablePath = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome', '/usr/bin/chromium'].find(p => p && existsSync(p));
const browser = await chromium.launch({executablePath, args:['--enable-unsafe-swiftshader','--use-angle=swiftshader']});
const server = serve();
try {
  await once(server,'listening');
  for (const mobile of [false,true]) {
    const page = await browser.newPage({viewport:mobile?{width:390,height:800}:{width:1200,height:760},
      hasTouch:mobile, deviceScaleFactor:mobile?2:1});
    const errors = [];
    page.on('pageerror',e=>{console.error(e); errors.push(e.message);});
    await page.goto('http://127.0.0.1:'+server.address().port+(mobile?'/?webgl':'/'));
    await page.waitForFunction(()=>window.demo?.viewport().count===1000,null,{timeout:12000});
    const box = await page.locator('main').boundingBox();
    const view = () => page.evaluate(()=>demo.viewport());
    const initial = await view();
    assert.ok(initial.width > 200 && initial.width < box.width);
    const x = box.x+100, y = box.y+130;
    await page.mouse.move(x,y);
    await page.mouse.wheel(0,-150);
    await page.waitForFunction(w=>demo.viewport().barWidth>w,initial.barWidth,{timeout:3000});
    await page.selectOption('#tool','1');
    const point = (x,y)=>mobile?page.touchscreen.tap(x,y):page.mouse.click(x,y);
    await point(x,y);
    await point(x+115,y+70);
    const results = await page.evaluate(async()=>{
      const c = demo;
      const check = (ok,msg)=>{ if (!ok) throw Error(msg); };
      const saved = c.saveDrawings();
      check(JSON.parse(saved).drawings.length===1,'draw');
      check(c.undo() && c.redo() && c.restoreDrawings(saved),'drawing state');
      const t = c.xToTime(90);
      check(Number.isFinite(t) && c.xToTime(c.timeToX(t))===t,'time conversion');
      check(Math.abs(c.yToPrice(c.priceToY(123))-123)<1e-6,'price conversion');
      const id = c.addIndicator('sma');
      check(c.setInputs(id,[15]) && c.indicators().rows[0].inputs[0].value===15,'inputs');
      check(c.removeIndicator(id),'remove');
      c.registerIndicator('custom','indicator("Custom"); plot(close);');
      check(c.addIndicator('custom') != null,'custom indicator');
      let drew=0, cleaned=0;
      const off = c.use(chart=>{
        const remove = chart.addOverlay(()=>drew++);
        return ()=>{remove(); cleaned++;};
      });
      await new Promise(requestAnimationFrame);
      off(); off();
      check(drew && cleaned===1,'overlay cleanup');
      let finish, emit, stopped=0;
      const stale = c.setSource({load:()=>new Promise(r=>finish=r)});
      const bar = time=>({time,open:1,high:3,low:0,close:2});
      await c.setSource({load:()=>[bar(60000)],subscribe(push){ emit=push; return ()=>stopped++; }});
      finish([]); await stale;
      emit(bar(120000));
      check(c.viewport().count===2,'source race');
      check(c.prepend([bar(0)])===1,'prepend');
      check(!c.update(bar(60000)) && c.update(bar(120000)),'upsert');
      check(c.tick(180000,3),'tick');
      let rejected=false;
      try { c.setData([bar(5),bar(4)]); } catch { rejected=true; }
      check(rejected && c.viewport().count===4,'atomic validation');
      await c.setSource({load:()=>new Float64Array([0,1,3,0,2,1]),subscribe:()=>()=>stopped++});
      emit(bar(60000));
      check(c.viewport().count===1 && stopped===1,'unsubscribe');
      c.destroy(); c.destroy();
      check(!document.querySelector('canvas') && stopped===2,'destroy');
      return 'passed';
    });
    assert.deepEqual(errors,[]);
    console.log(mobile?'Touch':'Desktop',results);
    await page.close();
  }
} finally { server.close(); await browser.close(); }
