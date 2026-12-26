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
    const afterMinus = await view();
    await page.keyboard.press('Equal');
    assert.ok((await view()).barWidth > afterMinus.barWidth,'= zooms in');
    await page.keyboard.press('Home');
    const reset = await view();
    assert.equal(reset.barWidth,initial.barWidth,'Home resets zoom');
    assert.equal(reset.right,initial.right,'Home returns to newest bars');
    await page.keyboard.press('Control+ArrowLeft');
    assert.equal((await view()).right,reset.right,'modified arrows remain browser shortcuts');
    if (!mobile) {
      await page.evaluate(()=>demo.zoom(.25));
      const zoomedOut = await view();
      await page.keyboard.press('ArrowLeft');
      assert.ok(zoomedOut.right-(await view()).right>3,'ArrowLeft crosses more than three bars when zoomed out');
      await page.keyboard.press('Home');
    }
    const choose = async ms => {
      if (mobile) await page.selectOption('#compact',String(ms));
      else await page.click('#periods button[value="'+ms+'"]');
      assert.equal(await page.evaluate(()=>demo.timeframe()),ms);
    };
    await choose(86400000);
    assert.ok((await view()).count>=63);
    await choose(60000);
    assert.equal((await view()).count,91000);
    // A timeframe of your own: the + button, or the last choice of the narrow list.
    const listed = page.evaluate(()=>new Promise(r=>demo.element.addEventListener('timeframeschange',e=>r(e.detail),{once:true})));
    if (mobile) await page.selectOption('#compact','custom');
    else await page.click('#periods [data-custom]');
    await page.fill('#panel input[aria-label="Length"]','7');
    await page.keyboard.press('Enter');
    assert.ok((await listed).includes(420000));
    assert.equal(await page.evaluate(()=>demo.timeframe()),420000);
    assert.equal(await page.evaluate(()=>demo.removeTimeframe(420000)),false,'the shown timeframe stays');
    await choose(420000);
    await choose(60000);
    assert.equal(await page.evaluate(()=>demo.removeTimeframe(420000)),true);
    assert.ok(!(await page.evaluate(()=>demo.timeframes)).includes(420000));
    if (!mobile) {
      // Too many timeframe buttons for the width: the menu takes their place.
      const shown = id => page.locator('#'+id).isVisible();
      const many = [2,3,10,20,45,90,120,180,300].map(m=>m*60000);
      await page.evaluate(list=>list.forEach(ms=>demo.addTimeframe(ms)),many);
      await page.setViewportSize({width:800,height:760});
      await page.waitForTimeout(100);
      assert.equal(await shown('compact'),true,'the menu when the buttons do not fit');
      assert.equal(await shown('periods'),false);
      assert.equal(await shown('scripts'),true,'Scripts stays in view');
      await page.evaluate(list=>list.forEach(ms=>demo.removeTimeframe(ms)),many);
      await page.setViewportSize({width:1200,height:760});
      await page.waitForTimeout(100);
      assert.equal(await shown('periods'),true,'the buttons again when they fit');
    }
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
    // Save the indicators as a template, take them off, and put them on again.
    const kept = page.evaluate(()=>new Promise(r=>demo.element.addEventListener('indicatortemplateschange',e=>r(e.detail),{once:true})));
    await page.fill('#panel input[aria-label="Template name"]','Signals');
    await page.keyboard.press('Enter');
    assert.equal((await kept)[0].name,'Signals');
    await page.fill('#panel input[aria-label="Template name"]','Second');
    await page.keyboard.press('Enter');
    const names = page.locator('#panel .template-name');
    await page.locator('#panel section:has(> .template-name)').first().getByText('Delete',{exact:true}).press('Enter');
    assert.equal(await names.first().evaluate(el=>el.matches(':focus')),true,'focus the surviving name');
    await page.keyboard.press('Enter');
    assert.deepEqual(await names.allTextContents(),['Second'],'repeated Enter cannot delete another template');
    await page.getByText('Remove',{exact:true}).click();
    await page.getByRole('button',{name:'Replace'}).click();
    assert.equal(await page.evaluate(()=>demo.indicators().rows.length),1);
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
    await page.click('#panel [aria-label="Hide"]');
    assert.equal(await page.getAttribute('#panel [aria-label="Hide"]','aria-pressed'),'true');
    await page.click('#panel [aria-label="Hide"]');
    // Put the drawing in a folder in a folder. The folder goes into the saved drawings.
    await page.click('#panel [aria-label="Folder"]');
    await page.fill('#panel input[aria-label="Folder"]','London/Breakouts');
    await page.keyboard.press('Enter');
    const folder = ()=>page.evaluate(()=>JSON.parse(demo.saveDrawings()).drawings[0][20]);
    assert.deepEqual(await folder(),{v:1,path:[['London',false,false],['Breakouts',false,false]]});
    assert.equal(await page.locator('#panel .folder').count(),2);
    // A folder folds shut and opens again. Its drawings go out of the list and back.
    const london = page.locator('#panel .folder').first().locator('button').first();
    const folders = page.locator('#panel .folder');
    await folders.nth(1).locator('button').first().click();
    await london.click();
    await folders.first().locator('[aria-label="Rename"]').press('Enter');
    await page.fill('#panel input[aria-label="Folder"]','Tokyo');
    await page.keyboard.press('Enter');
    assert.equal(await london.textContent(),'Tokyo');
    assert.ok(await london.evaluate(el=>el.matches(':focus')),'focus follows the renamed folder');
    assert.equal(await london.getAttribute('aria-expanded'),'false');
    assert.equal(await page.locator('#panel .folder').count(),1);
    await page.locator('#panel .folder').first().locator('button').first().click();
    assert.equal(await page.locator('#panel .folder').count(),2);
    const nested = folders.nth(1).locator('button').first();
    assert.equal(await nested.getAttribute('aria-expanded'),'false','descendant stays folded');
    await nested.click();
    await page.click('#panel [aria-label="Folder"]');
    await page.fill('#panel input[aria-label="Folder"]','Tokyo/Breakouts/Entry/Levels/A/B/C/Long folder name');
    await page.keyboard.press('Enter');
    assert.equal(await folders.count(),8);
    const compactRows = () => page.locator('#panel .drawing-row').evaluateAll(rows =>
      rows.length===9 && rows.every(el=>el.offsetHeight<=40 && el.scrollWidth<=el.clientWidth+1));
    assert.ok(await compactRows(),'all eight levels fit without wrapping');
    if (mobile) {
      await page.setViewportSize({width:320,height:800});
      assert.ok(await compactRows(),'deep folders stay compact on small phones');
      await page.setViewportSize({width:390,height:800});
    }
    await page.locator('#panel .folder [aria-label="Hide"]').first().click();
    assert.equal((await folder()).path[0][1],true,'the folder is hidden');
    await page.locator('#panel .folder [aria-label="Hide"]').first().click();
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
      c.addIndicator('rsi');
      const template=c.saveIndicators();
      c.removeIndicator(c.indicators().rows[0].id);
      c.restoreIndicators(template);
      check(c.indicators().rows.length===1 && c.indicators().rows[0].script==='rsi','template');
      let refused=0;
      try { c.restoreIndicators(template,{add:true}); } catch { refused++; }
      try { c.restoreIndicators('{"version":1,"indicators":[{"script":"nope"}]}'); } catch { refused++; }
      check(refused===2 && c.indicators().rows.length===1,'template is all or nothing');
      c.removeIndicator(c.indicators().rows[0].id);
      const tpo=c.addIndicator('tpo');
      check(tpo!=null && c.removeIndicator(tpo),'tpo');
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
      const {createChartLayout}=await import('/index.js');
      const group=await createChartLayout(document.querySelector('main'),{forceWebGL:true,autoScroll:false});
      const [a,b]=group.charts;
      const wait=async()=>{for(let i=0;i<5;i++)await new Promise(requestAnimationFrame);};
      const rows=Array.from({length:3000},(_,i)=>bar(i*60000));
      let loads=0, stops=0, send, finishOld;
      const old=group.setSource({load:()=>new Promise(done=>finishOld=done)});
      await group.setSource({load:()=>{loads++;return rows;},subscribe(fn){send=fn;return ()=>stops++;}});
      finishOld([]); await old;
      await wait();
      check(a.viewport().count===3000 && b.viewport().count===600,'shared snapshot');
      a.setTimeframe(900000);
      send(bar(3000*60000));
      check(a.viewport().count===201 && b.viewport().count===601 && loads===1 && stops===0,'one live subscription');
      await group.setSource(null);
      group.setData(rows.slice(0,31));
      send(bar(3001*60000));
      check(a.viewport().count===3 && b.viewport().count===7,'rewind and ignore old source');
      group.setData(rows);
      a.setTimeframe(60000);
      await wait();
      a.pan(250);
      await wait();
      check(Math.abs(a.viewport().to-b.viewport().to)<=300000,'pan across timeframes');
      group.setLayout({direction:'rows',split:.6,active:1,time:false});
      await wait();
      check(group.activeChart===b && group.layout().split===.6,'active pane');
      const before=a.viewport().right;
      b.pan(60);
      await wait();
      check(before===a.viewport().right,'unlink time');
      const empty=b.saveDrawings();
      a.restoreDrawings(saved);
      group.setLayout({drawings:true,indicators:true});
      a.addIndicator('sma');
      await wait();
      check(a.saveDrawings()===b.saveDrawings() && b.saveDrawings()!==empty,'link drawings');
      check(a.saveIndicators()===b.saveIndicators() && b.indicators().rows.length>0,'link indicators');
      group.setLayout({drawings:false});
      check(b.saveDrawings()===empty && a.saveDrawings()!==empty,'restore independent drawings');
      await group.setSource({load:()=>rows,subscribe:()=>()=>stops++});
      window.group=group;
      window.checkCleanup=()=>check(stops===2,'layout unsubscribed exactly once');
      return 'passed';
    });
    const separator=page.getByRole('separator',{name:'Resize charts'});
    assert.equal(await separator.isVisible(),!mobile);
    for (const name of ['Stack','Maximize']) {
      assert.equal(await page.getByRole('button',{name,exact:true}).isVisible(),!mobile);
    }
    if (mobile) await page.getByRole('button',{name:'Chart 1',exact:true}).tap();
    else {
      await separator.press('ArrowDown');
      assert.equal(await separator.getAttribute('aria-valuenow'),'65');
    }
    await page.evaluate(()=>{
      if(group.activeChart.element.parentElement.parentElement.inert) throw Error('hidden active pane');
      group.destroy(); group.destroy(); checkCleanup();
      if(document.querySelector('canvas')) throw Error('layout cleanup');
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
