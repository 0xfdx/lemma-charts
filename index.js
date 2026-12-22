import { mountControls } from './controls.js';
import init, { CandleChart } from './pkg/lemma_charts.js';

let ready;
function pack(rows) {
  if (rows instanceof Float64Array) return rows;
  if (!Array.isArray(rows)) throw new TypeError('Expected candles or Float64Array');
  const data = new Float64Array(rows.length * 6);
  for (const [i, {time, open, high, low, close, volume = 0}] of rows.entries()) {
    const values = [time, open, high, low, close, volume];
    if (!values.every(Number.isFinite)) throw new TypeError('Expected numeric candle fields');
    data.set(values, i * 6);
  }
  return data;
}

export async function createChart(container, options = {}) {
  const {intervalMs = 60000, decimals = 2, maxBars = 0, autoScroll = true,
    reducedMotion = matchMedia('(prefers-reduced-motion: reduce)').matches} = options;
  if (!Number.isSafeInteger(intervalMs) || intervalMs <= 0 ||
      !Number.isInteger(decimals) || decimals < 0 || decimals > 12 ||
      !Number.isInteger(maxBars) || maxBars < 0 || maxBars > 0x7fffffff)
    throw new RangeError('Invalid chart configuration');
  const controls=options.controls!==false;
  const fits=ms=>Number.isSafeInteger(ms)&&ms>=intervalMs&&ms%intervalMs===0;
  let timeframes=Object.freeze([...new Set([intervalMs,...(options.timeframes??[60000,300000,900000,3600000,14400000,86400000])])]
    .filter(fits).sort((a,b)=>a-b));
  let period=intervalMs, syncControls;
  await (ready ??= init(options.wasm ? {module_or_path: options.wasm} : undefined)
    .catch(error => { ready = undefined; throw error; }));
  const root = document.createElement('div');
  root.style.cssText = 'position:relative;width:100%;height:100%;touch-action:none;user-select:none;overflow:hidden';
  const wrapper=document.createElement('div');
  wrapper.style.cssText='position:relative;width:100%;height:100%;container-type:inline-size';
  wrapper.append(root);
  if(controls) {
    root.style.height='calc(100% - 48px)';
    root.style.top='48px';
  }
  root.tabIndex = 0;
  root.setAttribute('aria-label', options.label ?? 'Candlestick chart');
  const [shapes, text, overlay] = Array.from({length:3}, () => {
    const canvas = document.createElement('canvas');
    canvas.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;pointer-events:none';
    root.append(canvas);
    return canvas;
  });
  const ctx = overlay.getContext('2d');
  let scale = devicePixelRatio || 1;
  const engine = await CandleChart.create(shapes, text, scale, !!options.forceWebGL);
  engine.configure(intervalMs, decimals, maxBars, autoScroll, reducedMotion);
  engine.chart_shift(!!options.chartShift);
  const lifetime = new AbortController();
  const layers = new Set(), cleanups = new Set();
  let frame, disposed = false, source;
  function invalidate() {
    if (!disposed && frame == null) frame = requestAnimationFrame(render);
  }
  function render(now) {
    frame = null;
    engine.frame(now);
    if (engine.running()) invalidate();
    syncControls?.();
    for (const message of engine.notices()) {
      root.dispatchEvent(new CustomEvent('chartalert',{detail:message}));
      if(disposed)return;
    }
    ctx.clearRect(0, 0, overlay.width, overlay.height);
    if (signalsEnabled) {
      const v=chart.viewport();
      ctx.save();
      ctx.scale(scale,scale);
      ctx.beginPath();
      ctx.rect(0,0,v.width,v.height);
      ctx.clip();
      const marks=chart.signals(Math.max(0,Math.floor(v.right-v.width/v.barWidth)),Math.max(0,Math.ceil(v.right)));
      ctx.font='500 11px "Plus Jakarta Sans",ui-sans-serif,system-ui,sans-serif';
      let edge=-Infinity;
      for(const mark of marks){
        const x=chart.timeToX(mark.time), y=chart.priceToY(mark.price);
        if(x==null)continue;
        ctx.fillStyle='#e6a34a';
        ctx.beginPath();ctx.arc(x,y,3.5,0,Math.PI*2);ctx.fill();
        if(x>edge){
          ctx.fillText(mark.label,x+4,y-8);
          edge=x+ctx.measureText(mark.label).width+12;
        }
      }
      ctx.restore();
    }
    for (const draw of layers) {
      ctx.save();
      ctx.scale(scale, scale);
      try { draw(ctx, chart); } finally { ctx.restore(); }
    }
  }
  function resize() {
    scale = devicePixelRatio || 1;
    const width = Math.max(1, Math.round(root.clientWidth * scale));
    const height = Math.max(1, Math.round(root.clientHeight * scale));
    for (const canvas of root.children) {
      if (canvas.width !== width) canvas.width = width;
      if (canvas.height !== height) canvas.height = height;
    }
    engine.resize(width, height, scale);
    invalidate();
  }
  const observer = new ResizeObserver(resize);
  function stopSource() {
    const old = source;
    source = undefined;
    old?.abort();
  }
  async function setSource(adapter) {
    stopSource();
    if (!adapter) return;
    const controller = source = new AbortController();
    const {signal} = controller;
    try {
      const rows = await adapter.load({signal});
      if (signal.aborted) return;
      chart.setData(rows);
      const off = await adapter.subscribe?.(bar => {
        if (!signal.aborted) chart.update(bar);
      }, {signal});
      if (typeof off === 'function') {
        if (signal.aborted) off();
        else signal.addEventListener('abort', off, {once:true});
      }
    } catch (error) {
      if (signal.aborted) return;
      stopSource();
      throw error;
    }
  }
  const change = fn => (...args) => {
    if (disposed) throw new Error('Chart destroyed');
    const result = fn(...args);
    invalidate();
    return result;
  };
  let signalsEnabled=false;
  // The list of timeframes changed. The page can keep it for the next visit.
  function listChanged(list) {
    timeframes=Object.freeze(list.sort((a,b)=>a-b));
    root.dispatchEvent(new CustomEvent('timeframeschange',{detail:timeframes}));
  }
  const chart = {
    get timeframes() { return timeframes; }, timeframe:()=>period,
    setTimeframe:change(ms=>{
      if(!timeframes.includes(ms))throw new RangeError('Unsupported timeframe');
      if(engine.timeframe(ms))period=ms;
    }),
    addTimeframe:change(ms=>{
      if(!fits(ms))throw new RangeError('Unsupported timeframe');
      if(timeframes.includes(ms))return false;
      listChanged([...timeframes,ms]);
      return true;
    }),
    removeTimeframe:change(ms=>{
      if(ms===intervalMs||ms===period||!timeframes.includes(ms))return false;
      listChanged(timeframes.filter(t=>t!==ms));
      return true;
    }),
    scroll(){
      const [auto,shift,fixedX,shiftX]=engine.scroll_options();
      return {autoScroll:!!auto,chartShift:!!shift,fixedX:fixedX/scale,shiftX:shiftX/scale};
    },
    setAutoScroll:change(on=>engine.auto_scroll(on)),
    setChartShift:change(on=>engine.chart_shift(on)),
    removeScript:change(name=>engine.remove_script(name)),
    scripts:()=>JSON.parse(engine.scripts()).scripts,
    signals:(start=0,end=chart.viewport().count)=>JSON.parse(engine.signals(start,end))
      .map(([id,time,price,label])=>({id,time,price,label})),
    element: root, invalidate, setSource: change(setSource),
    setData: change(rows => engine.write(pack(rows), 0)),
    prepend: change(rows => engine.write(pack(rows), 1)),
    update: change(row => !!engine.write(pack([row]), 2)),
    tick: change((time, price, volume = 0) => {
      if (!Number.isSafeInteger(time) || !Number.isFinite(price) || !Number.isFinite(volume) || volume < 0)
        throw new TypeError('Invalid tick');
      return engine.tick_price(time, price, volume);
    }),
    setTheme: change(({background, grid, up, down, crosshair, text, hollow = false}) => {
      const colors = [background, grid, up, down, crosshair, text];
      if (!colors.every(c => Number.isInteger(c) && c >= 0 && c <= 0xffffff))
        throw new TypeError('Expected six RGB colors');
      engine.theme(colors, hollow);
    }),
    viewport() {
      const [w,h,from,to,count,width,right] = engine.viewport();
      return {width:w/scale, height:h/scale, from, to, count, barWidth:width/scale, right};
    },
    timeToX: t => { const x = engine.x(t); return x == null ? undefined : x/scale; },
    xToTime: x => engine.time(x*scale),
    priceToY: p => engine.y(p)/scale,
    yToPrice: y => engine.price(y*scale),
    zoom: change((factor, x = chart.viewport().width/2) => {
      if (!Number.isFinite(factor) || factor <= 0 || !Number.isFinite(x)) throw new RangeError("Invalid zoom");
      engine.zoom(factor, x*scale);
    }),
    pan: change(dx => {
      if (!Number.isFinite(dx)) throw new RangeError("Invalid pan");
      engine.pan(dx*scale);
    }),
    reset: change(() => engine.reset()),
    drawingTools: JSON.parse(engine.drawing_tools()),
    setTool: change(id => engine.drawing_tool(id)),
    activeTool: () => engine.active_tool(),
    setMagnet: change(on => engine.drawing_magnet(on)),
    undo: change(() => engine.drawing_undo()),
    redo: change(() => engine.drawing_redo()),
    removeSelected: change(() => engine.drawing_remove_selected()),
    saveDrawings: () => engine.drawings_json(),
    restoreDrawings: change(json => engine.restore(json)),
    addIndicator: change(name => {signalsEnabled=true;return engine.add_indicator(name);}),
    setInputs: change((id, inputs) => engine.inputs(id, inputs)),
    removeIndicator: change(id => engine.remove_indicator(id)),
    registerIndicator: change((name, script) => engine.script(name, script)),
    indicators: () => JSON.parse(engine.indicators()),
    saveIndicators: () => engine.indicators_template(),
    restoreIndicators: change((json, {add = false} = {}) => {
      if (typeof json !== 'string') throw new TypeError('Expected saved indicators as text');
      const problem = engine.indicators_apply(json, !!add);
      if (problem) throw new Error(problem);
      // Signal scripts put marks on the chart. A template may hold one.
      signalsEnabled = true;
    }),
    addOverlay: change(draw => {
      layers.add(draw);
      return () => { layers.delete(draw); invalidate(); };
    }),
    use: change(plugin => {
      const cleanup = plugin(chart);
      const off = () => { if (cleanups.delete(off)) cleanup?.(); };
      cleanups.add(off);
      return off;
    }),
    destroy() {
      if (disposed) return;
      disposed = true;
      stopSource();
      lifetime.abort();
      observer.disconnect();
      cancelAnimationFrame(frame);
      layers.clear();
      try { for (const off of cleanups) off(); }
      finally { engine.free(); wrapper.remove(); }
    }
  };
  try {
    container.append(wrapper);
    if(controls){
      const host=document.createElement('div');
      wrapper.append(host);
      syncControls=mountControls(host,chart,engine,lifetime.signal,options);
    }
    resize();
    observer.observe(root);
    window.addEventListener('resize', resize, {signal:lifetime.signal});
    // The text on the chart uses fonts of the page. When the page gets a font, draw again with it.
    document.fonts?.addEventListener('loadingdone', resize, {signal:lifetime.signal});
    interactions(root, engine, () => scale, lifetime.signal, invalidate);
    if (options.theme) chart.setTheme(options.theme);
    if (options.data) chart.setData(options.data);
    return chart;
  } catch (error) { chart.destroy(); throw error; }
}

function interactions(root, engine, scale, signal, invalidate) {
  const points = new Map();
  let mode;
  function listen(name, handle) {
    root.addEventListener(name, e => { handle(e); invalidate(); }, {signal, passive:false});
  }
  function position(e) {
    const box = root.getBoundingClientRect();
    return [(e.clientX-box.left)*scale(), (e.clientY-box.top)*scale()];
  }
  function span() {
    const [[a,b],[x,y]] = points.values();
    return [Math.hypot(x-a,y-b), (a+x)/2];
  }
  function end(cancel, t) {
    if (mode === 'stroke') engine.drawing_stroke_end(cancel);
    if (mode === 'edit') engine.drawing_end(cancel);
    if (mode === 'pan') cancel ? engine.cancel() : engine.up(t);
    mode = null;
  }
  listen('pointerdown', e => {
    if (e.button !== 0 || points.size === 2) return;
    root.focus({preventScroll:true});
    root.setPointerCapture(e.pointerId);
    const [x,y] = position(e), touch = e.pointerType !== 'mouse';
    points.set(e.pointerId, [x,y]);
    engine.drawing_keys(e.shiftKey, e.ctrlKey);
    if (points.size === 2) {
      end(true, e.timeStamp);
      engine.pinch();
      mode = 'pinch';
    } else if (engine.drawing_stroke_begin(x,y)) mode = 'stroke';
    else if (engine.active_tool()) mode = 'point';
    else if (engine.drawing_begin(x,y,touch,e.altKey)) mode = 'edit';
    else {
      mode = 'pan';
      engine.down(x,y,e.timeStamp,touch);
    }
  });
  listen('pointermove', e => {
    const [x,y] = position(e);
    if (points.size && !points.has(e.pointerId)) return;
    const before = points.size === 2 && span();
    if (points.size) points.set(e.pointerId,[x,y]);
    engine.drawing_keys(e.shiftKey, e.ctrlKey);
    if (before) {
      const [distance, center] = span();
      if (before[0] && distance) engine.zoom(distance/before[0],before[1]);
      engine.pan(center-before[1]);
    } else if (mode === 'stroke') engine.drawing_stroke_to(x,y);
    else if (mode === 'edit') engine.drawing_drag_to(x,y);
    else if (mode === 'pan') engine.drag(x,y,e.timeStamp);
    else {
      engine.mov(x,y);
      engine.drawing_hover(x,y,e.pointerType !== 'mouse');
    }
  });
  for (const name of ['pointerup','pointercancel','lostpointercapture']) listen(name, e => {
    if (!points.delete(e.pointerId)) return;
    if (name === 'pointerup' && mode === 'point') engine.drawing_click(...position(e));
    end(name !== 'pointerup', e.timeStamp);
  });
  listen('pointerleave', () => { if (!points.size) engine.leave(); });
  listen('dblclick', e => {
    if (engine.active_tool()) engine.drawing_finish();
    else engine.double_click(...position(e));
  });
  listen('wheel', e => {
    e.preventDefault();
    const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? root.clientHeight : 1;
    if (Math.abs(e.deltaX) > Math.abs(e.deltaY)) engine.pan(-e.deltaX*unit*scale());
    else engine.zoom(Math.exp(Math.min(1, Math.max(-1,-e.deltaY*unit/400))),position(e)[0]);
  });
  listen('keydown', e => {
    if (e.key === 'Escape') {
      end(true,e.timeStamp);
      engine.drawing_tool(0);
      engine.drawing_deselect();
    } else if (e.key === 'Delete' || e.key === 'Backspace') engine.drawing_remove_selected();
    else if (e.key === 'Enter') engine.drawing_finish();
    else if (e.key.startsWith('Arrow')) {
      const delta={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,1],ArrowDown:[0,-1]}[e.key];
      if(!delta || !engine.nudge(...delta))return;
    }
    else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'z')
      e.shiftKey ? engine.drawing_redo() : engine.drawing_undo();
    else return;
    e.preventDefault();
  });
}
