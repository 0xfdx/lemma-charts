import { mountControls } from './controls.js';
import init, { CandleChart } from './pkg/lemma_charts.js';

let ready;
const internals = new WeakMap();

function sourceBinding(current) {
  let source;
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
      current().setData(rows);
      const off = await adapter.subscribe?.(bar => {
        if (!signal.aborted) current().update(bar);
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
  return {stopSource,setSource};
}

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
  let frame, disposed = false;
  const local = {engine};
  function invalidate() {
    if (!disposed && frame == null) frame = requestAnimationFrame(render);
  }
  function render(now) {
    frame = null;
    engine.frame(now);
    local.rendered?.();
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
  const {stopSource,setSource} = sourceBinding(() => chart);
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
    restoreDrawings: change(json => {const ok=engine.restore(json); if(ok)local.edited?.(); return ok;}),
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
    internals.set(chart,local);
    interactions(root, engine, () => scale, lifetime.signal, invalidate,local);
    if (options.theme) chart.setTheme(options.theme);
    if (options.data) chart.setData(options.data);
    return chart;
  } catch (error) { chart.destroy(); throw error; }
}

function interactions(root, engine, scale, signal, invalidate, local) {
  const points = new Map();
  let mode, moveBand, previousX;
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
    moveBand = undefined;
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
    else if ((moveBand = local.band?.(x,y))) {mode = 'band'; previousX = x;}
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
    else if (mode === 'band') {moveBand(x-previousX); previousX=x;}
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
    const navigate = e.target === root && !e.ctrlKey && !e.metaKey && !e.altKey &&
      (!e.shiftKey || e.key === '+') && ['ArrowLeft','ArrowRight','+','=','-','Home'].includes(e.key);
    if (navigate && !JSON.parse(engine.drawing_state(false)).selected) {
      if (e.key === 'Home') engine.reset();
      else if (e.key === '+' || e.key === '=' || e.key === '-') {
        const [width] = engine.viewport();
        engine.zoom(e.key === '+' || e.key === '=' ? 1.2 : 1 / 1.2, width/2);
      } else {
        const [width,,,,,barWidth] = engine.viewport();
        const bars = Math.max(3, Math.round(width / barWidth / 50));
        engine.pan((e.key === 'ArrowLeft' ? bars : -bars) * barWidth);
      }
    } else if (e.key === 'Escape') {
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

// One source per layout, with independent aggregation and rendering in each pane.
export async function createChartLayout(container, options = {}) {
  const {layout = {}, sameInstrument = true} = options;
  const root = document.createElement('div');
  root.style.cssText = 'position:relative;display:flex;flex-direction:column;width:100%;height:100%;background:#131324;color:#eeeefb';
  const bar = document.createElement('div');
  bar.style.cssText = 'display:flex;align-items:center;gap:5px;padding:4px;overflow-x:auto;flex:none';
  const grid = document.createElement('div');
  grid.style.cssText = 'display:grid;position:relative;flex:1;min-height:0;min-width:0';
  if (options.controls !== false) root.append(bar);
  root.append(grid);
  const panes = [0,1].map(() => {
    const pane = document.createElement('div');
    pane.style.cssText = 'min-width:0;min-height:0;position:relative';
    return pane;
  });
  const divider = document.createElement('div');
  divider.tabIndex = 0;
  divider.setAttribute('role','separator');
  divider.setAttribute('aria-label','Resize charts');
  divider.setAttribute('aria-valuemin','20');
  divider.setAttribute('aria-valuemax','80');
  divider.style.cssText = 'background:#373454;touch-action:none';
  grid.append(panes[0], divider, panes[1]);
  container.append(root);
  const charts = [];
  const life = new AbortController();
  const {signal} = life;
  const state = {direction:'columns',split:0.5,active:0,maximized:false,
    time:true,crosshair:true,band:true,drawings:false,indicators:false};
  let narrow, observer, pending, independent, leader = 0;
  const buttons = [];
  const engines = [];
  function button(label, action, pressed, wideOnly = false) {
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = label;
    b.style.cssText = 'font:500 13px system-ui;color:inherit;white-space:nowrap;border:1px solid #474364;border-radius:8px;min-height:34px;padding:0 10px';
    b.addEventListener('click', action, {signal});
    buttons.push(() => {
      b.style.display = wideOnly && narrow ? 'none' : '';
      const on = pressed();
      b.setAttribute('aria-pressed', String(on));
      b.style.background = on ? '#594ac4' : '#1c1b30';
    });
    bar.append(b);
  }
  function paint() {
    const single = narrow || state.maximized;
    const rows = state.direction === 'rows';
    const tracks = state.split+'fr 8px '+(1-state.split)+'fr';
    grid.style.gridTemplateColumns = single || rows ? '100%' : tracks;
    grid.style.gridTemplateRows = single || !rows ? '100%' : tracks;
    divider.style.display = single ? 'none' : '';
    divider.style.cursor = rows ? 'row-resize' : 'col-resize';
    divider.setAttribute('aria-orientation', rows ? 'horizontal' : 'vertical');
    divider.setAttribute('aria-valuenow', String(Math.round(state.split*100)));
    panes.forEach((pane,i) => {
      const hidden = single && i !== state.active;
      pane.inert = hidden;
      pane.style.visibility = hidden ? 'hidden' : '';
      pane.style.position = hidden ? 'absolute' : 'relative';
      pane.style.inset = hidden ? '0' : '';
      pane.style.zIndex = hidden ? '-1' : '';
    });
    buttons.forEach(update => update());
    schedule();
  }
  function active(i) {
    if (state.active !== i) { state.active = i; paint(); }
  }
  function schedule() {
    if (!signal.aborted && pending == null) pending = requestAnimationFrame(sync);
  }
  function sync() {
    pending = null;
    const [a,b] = engines;
    const dirty = b.sync_pair(a,state.time,state.crosshair && !narrow && !state.maximized,
      state.band,sameInstrument,state.active === 1);
    charts.forEach((c,i) => { if (dirty & (1<<i)) c.invalidate(); });
    if (state.drawings && engines[1-leader].copy_annotations(engines[leader])) charts[1-leader].invalidate();
    const changes = [a.indicators_changed(),b.indicators_changed()];
    if (state.indicators && changes.some(Boolean)) {
      const i = changes[state.active] ? state.active : 1-state.active;
      mirrorIndicators(i);
    }
  }
  function mirrorIndicators(i) {
    const text = charts[i].saveIndicators();
    const target = charts[1-i];
    if (text === target.saveIndicators()) return;
    try {
      target.restoreIndicators(text);
      internals.get(target).engine.indicators_changed();
    } catch (e) {
      state.indicators = false;
      paint();
      target.element.dispatchEvent(new CustomEvent('chartalert',{detail:e.message}));
    }
  }
  function setLayout(patch) {
    if (signal.aborted) throw new Error('Layout destroyed');
    const next = {...state,...patch};
    if (!['rows','columns'].includes(next.direction) || ![0,1].includes(next.active)
        || !Number.isFinite(next.split) || next.split < .2 || next.split > .8
        || Object.keys(patch).some(k=>!Object.hasOwn(state,k) || typeof patch[k] !== typeof state[k]))
      throw new RangeError('Invalid chart layout');
    if (!sameInstrument && (next.drawings || next.indicators)) throw new Error('These links require the same instrument');
    if (next.drawings !== state.drawings) {
      if (next.drawings) {
        independent = charts[1].saveDrawings();
        leader = 0;
        if (engines[1].copy_annotations(engines[0])) charts[1].invalidate();
      } else {
        if (leader === 1) charts[0].restoreDrawings(charts[1].saveDrawings());
        charts[1].restoreDrawings(independent);
      }
    }
    const enable = next.indicators && !state.indicators;
    Object.assign(state,next);
    if (enable) mirrorIndicators(0);
    paint();
  }
  const feed = sourceBinding(() => api);
  const both = method => (...args) => charts.forEach(c => c[method](...args));
  const api = {
    charts, get activeChart() {return charts[state.active];},
    layout:()=>({...state}), setLayout,
    setSource(adapter) {
      if (signal.aborted) throw new Error('Layout destroyed');
      if (adapter) for (const chart of charts) chart.setSource(null);
      return feed.setSource(adapter);
    },
    setData:rows=>both('setData')(pack(rows)), prepend:rows=>both('prepend')(pack(rows)),
    update:both('update'), tick:both('tick'), reset:both('reset'),
    destroy() {
      if (signal.aborted) return;
      life.abort();
      observer?.disconnect();
      cancelAnimationFrame(pending);
      feed.stopSource();
      for (const chart of charts) chart.destroy();
      root.remove();
    }
  };
  try {
    for (const i of [0,1]) {
      const chart = await createChart(panes[i], {...options,label:(options.label ?? 'Chart')+' '+(i+1)});
      charts.push(chart);
    }
    Object.freeze(charts);
    const periods = options.periods ?? [charts[0].timeframe(), charts[1].timeframes[1] ?? charts[1].timeframe()];
    charts.forEach((c,i) => {
      c.setTimeframe(periods[i]);
      const local = internals.get(c);
      engines.push(local.engine);
      local.rendered = schedule;
      local.edited = () => {leader = i;};
      c.use(() => api.destroy);
      for (const type of ['pointerdown','focusin','wheel','keydown']) {
        panes[i].addEventListener(type,()=>{active(i); leader=i;},{signal,capture:true});
      }
      c.element.addEventListener('pointerenter',()=>active(i),{signal});
      local.band = (x,y) => {
        if (state.time || !state.band || narrow || state.maximized || !local.engine.band_at(x,y)) return;
        const other = charts[1-i];
        return dx => { local.engine.drag_band(internals.get(other).engine,dx); other.invalidate(); };
      };
    });
    for (const i of [0,1]) button('Chart '+(i+1),()=>{
      active(i);
      charts[i].element.focus({preventScroll:true});
    },()=>state.active===i);
    button('Stack',()=>setLayout({direction:state.direction==='rows'?'columns':'rows'}),()=>state.direction==='rows',true);
    button('Maximize',()=>setLayout({maximized:!state.maximized}),()=>state.maximized,true);
    for (const key of ['time','crosshair','band',...(sameInstrument?['drawings','indicators']:[])]) {
      button(key==='band'?'Overview':'Link '+key,()=>setLayout({[key]:!state[key]}),()=>state[key]);
    }
    divider.addEventListener('pointerdown',e=>{
      if (e.button===0) divider.setPointerCapture(e.pointerId);
    },{signal});
    const resize = value => {
      if (Number.isFinite(value)) setLayout({split:Math.min(.8,Math.max(.2,value))});
    };
    divider.addEventListener('pointermove',e=>{
      if (!divider.hasPointerCapture(e.pointerId)) return;
      const r = grid.getBoundingClientRect();
      resize(state.direction==='rows'?(e.clientY-r.top-4)/(r.height-8):(e.clientX-r.left-4)/(r.width-8));
    },{signal});
    divider.addEventListener('keydown',e=>{
      const delta = {ArrowLeft:-.05,ArrowRight:.05,ArrowUp:-.05,ArrowDown:.05}[e.key];
      if (delta) { e.preventDefault(); resize(state.split+delta); }
    },{signal});
    observer = new ResizeObserver(()=>{
      const small = root.clientWidth < 640;
      if (narrow !== small) { narrow=small; paint(); }
    });
    observer.observe(root);
    narrow = root.clientWidth < 640;
    setLayout(layout);
    return api;
  } catch (error) { api.destroy(); throw error; }
}
