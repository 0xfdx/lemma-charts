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
    await page.goto('http://127.0.0.1:'+server.address().port+(mobile?'/playground/?webgl':'/playground/'));
    await page.waitForFunction(()=>window.demo?.viewport().count===91000,null,{timeout:12000});
    const chart = page.locator('div[aria-label="Candlestick chart"]');
    const box = await chart.boundingBox();
    const view = () => page.evaluate(()=>demo.viewport());
    const initial = await view();
    assert.ok(initial.width > 200 && initial.width < box.width);
    await chart.focus();
    await page.keyboard.press('ArrowLeft');
    const panned = await view();
    assert.ok(panned.right < initial.right,'ArrowLeft pans to older bars');
    await page.keyboard.press('ArrowRight');
    assert.equal((await view()).right,initial.right,'ArrowRight pans back to newer bars');
    await page.keyboard.press('ArrowLeft');
    const middle = await page.evaluate(()=>demo.xToTime(demo.viewport().width/2));
    await page.keyboard.press('Shift+Equal');
    const zoomed = await view();
    assert.ok(zoomed.barWidth > panned.barWidth,'+ zooms in');
    assert.equal(await page.evaluate(()=>demo.xToTime(demo.viewport().width/2)),middle,'+ keeps the middle bar');
    await page.keyboard.press('-');
    assert.ok((await view()).barWidth < zoomed.barWidth,'- zooms out');
    await page.keyboard.press('+');
    await page.keyboard.press('Home');
    const reset = await view();
    assert.equal(reset.barWidth,initial.barWidth,'Home resets zoom');
    assert.equal(reset.right,initial.right,'Home returns to newest bars');
    await page.keyboard.press('Control+ArrowLeft');
    assert.equal((await view()).right,reset.right,'modified arrows remain browser shortcuts');
    const choose = async ms => {
      if (mobile) await page.selectOption('#compact',String(ms));
      else await page.click('#periods button[value="'+ms+'"]');
      assert.equal(await page.evaluate(()=>demo.timeframe()),ms);
    };
    await choose(86400000);
    assert.ok((await view()).count>=63);
    await choose(60000);
    assert.equal((await view()).count,91000);
    await page.click('#shift');
    await page.click('#auto');
    const scroll=()=>page.evaluate(()=>demo.scroll());
    assert.equal((await scroll()).autoScroll,false);
    assert.equal((await scroll()).chartShift,true);
    for (const key of ['fixedX','shiftX']) {
      const start=(await scroll())[key]+box.x;
      const top=box.y+(key==='fixedX'?initial.height+1:1);
      await page.mouse.move(start,top);
      await page.mouse.down();
      await page.mouse.move(start-35,top,{steps:4});
      await page.mouse.up();
      assert.ok((await scroll())[key]<start-box.x-20,'move '+key);
    }
    await page.evaluate(()=>demo.pan(4000));
    const held=()=>page.evaluate(()=>demo.xToTime(demo.scroll().fixedX));
    const before=await held();
    await choose(300000);
    assert.ok(Math.abs(before-await held())<=300000,'lower marker holds time');
    await choose(60000);
    await page.click('#auto');
    await page.click('#shift');
    await page.click('#studies');
    await page.getByText('+ MA cross',{exact:false}).click();
    assert.ok(await page.evaluate(()=>demo.signals(90000,91000).length>0));
    await page.click('#studies');
    await page.getByText('Remove',{exact:true}).click();
    await page.click('#panel [aria-label="Close"]');
    await page.click('#scripts');
    await page.fill('textarea','strategy("Range"); signal("Rising", above(close, open));');
    await page.getByText('Save and apply').click();
    assert.ok(await page.evaluate(()=>demo.signals(90900,91000).length>0));
    await page.evaluate(()=>demo.removeIndicator(demo.indicators().rows[0].id));
    const x = box.x+100, y = box.y+130;
    await page.mouse.move(x,y);
    await page.mouse.wheel(0,-150);
    await page.waitForFunction(w=>demo.viewport().barWidth>w,initial.barWidth,{timeout:3000});
    await page.click('#draw-tools-toggle');
    await page.click('[data-draw="1"]');
    const point = (x,y)=>mobile?page.touchscreen.tap(x,y):page.mouse.click(x,y);
    await point(x,y);
    await point(x+115,y+70);
    await page.waitForSelector('#panel input[type=color]');
    await chart.focus();
    const selected = await page.evaluate(()=>JSON.parse(demo.saveDrawings()).drawings[0]);
    const selectedView = await view();
    await page.keyboard.press('ArrowRight');
    assert.notDeepEqual(await page.evaluate(()=>JSON.parse(demo.saveDrawings()).drawings[0]),selected,'ArrowRight moves the selected drawing');
    assert.equal((await view()).right,selectedView.right,'selected drawing does not pan the chart');
    await page.click('#draw-lock');
    await chart.focus();
    const locked = await page.evaluate(()=>demo.saveDrawings());
    for (const key of ['ArrowLeft','ArrowRight','+','-','Home']) {
      await page.keyboard.press(key);
      assert.deepEqual(await view(),selectedView,key+' leaves the view alone with a locked selection');
    }
    assert.equal(await page.evaluate(()=>demo.saveDrawings()),locked,'a locked drawing stays put');
    await page.click('#draw-lock');
    await page.fill('#panel input[type=number]','3');
    await page.getByText('Apply',{exact:true}).click();
    await page.click('#draw-all-toggle');
    await page.getByText('Hide',{exact:true}).click();
    await page.getByText('Show',{exact:true}).click();
    await page.click('#panel [aria-label="Close"]');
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
      const {createChart}=await import('/index.js');
      const bare=await createChart(document.querySelector('main'),{controls:false,forceWebGL:true,intervalMs:300000});
      check(!bare.timeframes.includes(60000),'no lower timeframe invented');
      check(bare.element.parentElement.children.length===1,'no controls on bare chart');
      bare.destroy();
      return 'passed';
    });
    assert.deepEqual(errors,[]);
    console.log(mobile?'Touch':'Desktop',results);
    await page.close();
  }
} finally { server.close(); await browser.close(); }

// ---- WebGPU and WebGL2 must draw the same picture ----
// Each of the two has its own shader file in crates/chart-render/src. Both must
// give the very same pixels: first for a plain candle chart, then with a drawing
// on it that has see-through fills, because both mix colors the same way.
// This needs a browser with WebGPU. The run above draws on the CPU, where Chrome
// has none, so this part starts Chrome again without that setting.
{
  const browser = await chromium.launch({executablePath});
  const server = serve();
  try {
    await once(server,'listening');
    const page = await browser.newPage({viewport:{width:700,height:900}, deviceScaleFactor:2});
    const errors = [];
    page.on('pageerror',e=>{console.error(e); errors.push(e.message);});
    await page.goto('http://127.0.0.1:'+server.address().port+'/playground/?webgl');
    await page.waitForFunction(()=>window.demo?.viewport().count===91000,null,{timeout:12000});
    const paths = await page.evaluate(async()=>{
      const {createChart}=await import('/index.js');
      demo.destroy();
      document.body.innerHTML='<div id="first" style="width:600px;height:400px"></div><div id="second" style="width:600px;height:400px"></div>';
      // Made-up candles from a fixed rule, so both charts get the same numbers on every run.
      const data=Array.from({length:400},(_,i)=>{
        const open=100+Math.sin(i/9)*8+Math.sin(i/2.3)*2, close=100+Math.sin((i+1)/9)*8+Math.sin((i+1)/2.3)*2;
        return {time:1700000000000+i*60000, open, close, high:Math.max(open,close)+1+Math.sin(i)*0.7, low:Math.min(open,close)-1-Math.cos(i)*0.7, volume:500+Math.sin(i/5)*300};
      });
      const used=[];
      window.pair=[];
      for (const [id,forceWebGL] of [['first',false],['second',true]]) {
        const root=document.getElementById(id);
        pair.push(await createChart(root,{forceWebGL,controls:false,reducedMotion:true,autoScroll:false,data}));
        const [shapes,text,overlay]=root.querySelectorAll('canvas');
        // Compare only the shapes. The text is drawn by the browser the same way for both.
        text.style.visibility=overlay.style.visibility='hidden';
        // A canvas that draws with WebGL2 hands back that same drawing. A WebGPU canvas hands back nothing.
        used.push(shapes.getContext('webgl2')?'WebGL2':'WebGPU');
      }
      await new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>setTimeout(done,200))));
      return used;
    });
    assert.deepEqual(errors,[]);
    assert.equal(paths[1],'WebGL2');
    if (paths[0]!=='WebGPU') console.log('Same picture on WebGPU and WebGL2: skipped, this browser has no WebGPU');
    else {
      const [first,second] = [await page.locator('#first').screenshot(), await page.locator('#second').screenshot()];
      assert.ok(first.length>2000,'the chart drew something');
      assert.ok(first.equals(second),'WebGPU and WebGL2 drew different pictures of the same plain chart');
      // Draw a Fibonacci retracement on the first chart and give the second one a copy of it.
      const box = await page.locator('#first').boundingBox();
      await page.evaluate(()=>pair[0].setTool(10));
      for (const [x,y] of [[.2,.75],[.8,.2]]) await page.mouse.click(box.x+box.width*x, box.y+box.height*y);
      await page.keyboard.press('Escape');
      // Take the mouse off both charts. A chart under the mouse shows a crosshair.
      await page.mouse.move(690,890);
      await page.evaluate(async()=>{
        pair[1].restoreDrawings(pair[0].saveDrawings());
        document.activeElement?.blur();
        await new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>setTimeout(done,200))));
      });
      const [filled,same] = [await page.locator('#first').screenshot(), await page.locator('#second').screenshot()];
      assert.ok(!filled.equals(first),'the drawing is on the chart');
      assert.ok(filled.equals(same),'WebGPU and WebGL2 drew different pictures of a drawing with see-through fills');
      console.log('Same picture on WebGPU and WebGL2: passed');
    }
  } finally { server.close(); await browser.close(); }
}
