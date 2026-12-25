// Per-instance shadow root keeps the drawing rail and its SVG templates isolated.
// The colors are the same ones the engine draws the chart with
// (crates/chart-core/src/scene.rs): violet for what you press and what is
// picked, red for delete, amber for a warning. The two fonts are used when
// the page has them. The library does not load a font by itself.
const markup = `<style>
:host{--ground:#0b0a14;--panel:#100e1c;--card:#141324;--raised:#191830;--edge:#272446;--edge-strong:#3a3566;--ink:#f2f0ff;--soft:#a9a5c8;--accent:#7b6cf6;--accent-deep:#6f5ff5;--accent-soft:rgba(123,108,246,.16);--accent-text:#9b90fb;--down:#f0485f;--warn:#e6a34a;--sans:"Plus Jakarta Sans",ui-sans-serif,system-ui,-apple-system,"Segoe UI",sans-serif;--mono:"JetBrains Mono",ui-monospace,"SF Mono",Menlo,Consolas,monospace;--bar:48px;--time-axis:25px;position:absolute;inset:0;pointer-events:none;font:500 13px/1.4 var(--sans);color:var(--ink);-webkit-font-smoothing:antialiased;-moz-osx-font-smoothing:grayscale}
*{box-sizing:border-box}
[hidden]{display:none!important}
button,input,select,textarea{font:inherit;color:inherit}
button{cursor:pointer;border:0;border-radius:8px;background:transparent;padding:0 10px;min-height:32px;white-space:nowrap}
button:hover,button[aria-expanded=true]{background:var(--raised)}
button[aria-pressed=true]{color:var(--accent-text);background:var(--accent-soft)}
button:disabled{opacity:.35;cursor:default}
input,select,textarea{min-height:34px;padding:0 10px;border:1px solid var(--edge);border-radius:8px;background:var(--ground)}
input:hover,select:hover,textarea:hover{border-color:var(--edge-strong)}
input[type=checkbox]{min-height:0;width:16px;height:16px;padding:0;accent-color:var(--accent-deep)}
input[type=color]{flex:none;width:40px;padding:3px;cursor:pointer}
:where(button,input,select,textarea,summary):focus-visible{outline:2px solid var(--accent-text);outline-offset:2px}
svg{flex:none;width:18px;height:18px;fill:none;stroke:currentColor;stroke-width:1.4;stroke-linecap:round;stroke-linejoin:round}
svg .dot{fill:currentColor;stroke:none}
header,#draw-tools,#panel,#hint{pointer-events:auto}
/* The bar over the chart. A group holds choices of one kind: the picked one is violet. */
header{height:var(--bar);display:flex;align-items:center;gap:8px;padding:0 8px;background:var(--panel);border-bottom:1px solid var(--edge);overflow-x:auto;scrollbar-width:none}
header::-webkit-scrollbar{display:none}
.group{flex:none;display:flex;gap:2px;padding:2px;border:1px solid var(--edge);border-radius:10px;background:var(--ground)}
.group button{display:grid;place-items:center;min-width:36px;min-height:0;height:28px;padding:0 9px;border-radius:7px;color:var(--soft)}
.group button:hover{color:var(--ink)}
.group button[aria-pressed=true]{color:#fff;background:var(--accent-deep)}
.plain{flex:none;display:inline-flex;align-items:center;gap:7px;height:34px;padding:0 12px;border:1px solid var(--edge);border-radius:10px}
.plain svg{width:16px;height:16px;color:var(--soft)}
.plain:hover,.plain[aria-expanded=true]{border-color:var(--edge-strong)}
select{appearance:none;-webkit-appearance:none;padding-right:30px;cursor:pointer;background:var(--ground) url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 12 12' fill='none' stroke='%23a9a5c8' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='m3 4.5 3 3 3-3'/%3E%3C/svg%3E") no-repeat right 10px center/12px}
#compact{display:none;flex:none;width:76px;height:34px;padding-left:12px;border-radius:10px;text-overflow:ellipsis}
/* Too many timeframe buttons for the width: the menu takes their place. */
header.crowded #periods{display:none}header.crowded #compact{display:block}
/* The window for lists and settings. */
#panel{position:absolute;z-index:6;left:62px;top:calc(var(--bar) + 8px);max-height:calc(100% - var(--bar) - 16px);width:min(340px,100% - 70px);padding:8px;border:1px solid var(--edge);border-radius:14px;background:var(--card);box-shadow:0 18px 48px rgba(0,0,0,.5);overflow:auto;overscroll-behavior:contain;scrollbar-width:thin;scrollbar-color:var(--edge) transparent}
#panel.wide{left:8px;width:min(430px,100% - 16px)}
#panel button{display:flex;align-items:center;gap:10px;min-height:36px;text-align:left}
#panel>button{width:100%}
#panel section{display:flex;align-items:center;gap:2px;flex-wrap:wrap}
#panel section>:first-child{flex:1;min-width:0;white-space:normal;overflow-wrap:anywhere}
#panel section>button~button{color:var(--soft);font-size:12px}
#panel section>button~button:hover{color:var(--ink)}
#panel .head{position:sticky;top:-8px;z-index:1;margin:-8px -8px 4px;padding:8px 8px 8px 16px;background:var(--card);border-bottom:1px solid var(--edge)}
#panel strong{display:block;font-size:14px;font-weight:600}
#panel .head button{width:32px;min-height:32px;padding:0;justify-content:center;color:var(--soft)}
#panel label{display:flex;align-items:center;gap:10px;min-height:36px;margin:4px 8px;color:var(--soft)}
#panel label>input:not([type=checkbox],[type=color]){flex:1;min-width:0;color:var(--ink)}
#panel label>input[type=number]{flex:none;width:96px;margin-left:auto;font-family:var(--mono);font-size:12px}
#panel label>input[type=checkbox],#panel label>input[type=color]{margin-left:auto}
#panel>select{width:calc(100% - 16px);margin:4px 8px}
#panel section>span:first-child{padding:0 10px}
#panel section>span~button{color:var(--soft);font-size:12px}
#panel section>span~button:hover{color:var(--ink)}
/* A row with a box to type in, and what goes with it. */
#panel section.inline{flex-wrap:nowrap;gap:8px;margin:4px 8px}
#panel section.inline>input{flex:1;min-width:0}
#panel section.inline>input[type=number]{font-family:var(--mono);font-size:12px}
#panel section.inline>select{flex:none}
/* Small picture buttons at the end of a row of the list of drawings. */
#panel section>.tiny{flex:none;display:grid;place-items:center;width:30px;min-height:30px;padding:0;color:var(--soft)}
#panel section>.tiny svg{width:16px;height:16px}
#panel section>.tiny:hover{color:var(--ink)}
#panel section>.tiny[aria-pressed=true]{color:var(--accent-text);background:transparent}
#panel section>.room{flex:none;width:30px}
@media (pointer:coarse){#panel section>.tiny,#panel section>.room{width:36px;min-height:36px}}
/* Folders of drawings. A hidden folder, and what is in it, is dimmed. */
#panel .drawing-row{padding-left:min(calc(var(--depth)*12px),15%)}
#panel .drawing-row>button:first-child{display:flex;align-items:center;gap:5px;padding:0 4px}
#panel .drawing-row .caption{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
#panel .template-name:focus-visible{outline:2px solid var(--accent-text);border-radius:6px}
#panel .folder>button:first-child svg{color:var(--soft)}
#panel .folder .fold{flex:none;width:9px;height:9px;stroke-width:1.2;transform:rotate(180deg)}
#panel .folder>[aria-expanded=false] .fold{transform:rotate(90deg)}
#panel .folder>[aria-expanded=true]:not(:hover){background:transparent}
#panel .off>:first-child{opacity:.5}
#panel small.heading{margin:6px 8px 0;padding:10px 0 4px;border-top:1px solid var(--edge);color:var(--ink);font-weight:600}
#panel .head+small.heading{margin-top:0;padding-top:4px;border-top:0}
#panel small{display:block;padding:6px 8px 4px;color:var(--soft);font-size:12px}
#panel small:empty{display:none}
#panel small.error{color:var(--warn)}
#panel .primary{justify-content:center;width:calc(100% - 16px);margin:8px 8px 4px;border-radius:999px;color:#fff;background:var(--accent-deep);font-weight:600}
#panel .primary:hover{background:var(--accent)}
#panel .danger{justify-content:center;color:var(--down)}
#panel .danger:hover{background:rgba(240,72,95,.12);color:var(--down)}
textarea{display:block;width:calc(100% - 16px);margin:4px 8px;padding:10px;font:12px/1.6 var(--mono);resize:vertical;tab-size:2}
details{margin:4px 0}
summary{cursor:pointer;margin:0 8px;padding:8px 0;color:var(--soft)}
details section{margin:0 8px}
details section label{min-width:0;max-width:32%;margin:2px 0!important}
details section input[type=number]{width:72px!important}
#hint{position:absolute;top:calc(var(--bar) + 44px);left:64px;max-width:calc(100% - 88px);padding:7px 12px;border:1px solid var(--edge);border-radius:10px;background:var(--card);color:var(--soft);font-size:12px;pointer-events:none}
#notice{position:absolute;bottom:38px;left:50%;transform:translateX(-50%);max-width:calc(100% - 32px);padding:10px 16px;border:1px solid var(--edge);border-left:3px solid var(--warn);border-radius:12px;background:var(--card);box-shadow:0 12px 32px rgba(0,0,0,.45)}
/* The drawing tools: a narrow rail at the left edge. It starts closed. */
#draw-tools{position:absolute;z-index:4;left:8px;top:calc(var(--bar) + 44px);display:flex;flex-direction:column;align-items:stretch;gap:3px;max-height:calc(100% - var(--bar) - 76px);padding:3px;border:1px solid var(--edge);border-radius:12px;background:var(--panel);background:color-mix(in srgb,var(--panel) 94%,transparent);box-shadow:0 8px 22px rgba(0,0,0,.32);backdrop-filter:blur(8px)}
#draw-tools button{flex:none;display:grid;place-items:center;width:34px;height:34px;min-height:0;padding:0;border-radius:8px;color:var(--soft)}
#draw-tools button:hover{color:var(--ink);background:var(--raised)}
#draw-tools button[aria-pressed=true]{color:var(--accent-text);background:var(--accent-soft)}
#draw-tools #draw-tools-toggle{width:38px;height:38px;border-radius:9px;color:var(--ink)}
#draw-tools #draw-tools-toggle[aria-expanded=true]{color:var(--accent-text);background:var(--raised)}
#draw-tools #draw-tools-toggle[aria-pressed=true]{color:#fff;background:var(--accent-deep)}
#draw-tools-body{display:flex;flex-direction:column;align-items:center;gap:1px;min-height:0;padding-top:3px;border-top:1px solid var(--edge);overflow-x:hidden;overflow-y:auto;overscroll-behavior:contain;scrollbar-width:none}
/* A group of tools: the button shows the tool used last. The narrow
   arrow next to it opens the list of all tools of the group. */
#draw-groups{display:flex;flex-direction:column;align-items:center;gap:1px}
#draw-tools .tool-group{flex:none;display:flex}
#draw-tools .tool-group>[data-draw]{border-radius:8px 0 0 8px}
#draw-tools .tool-group>.more{width:14px;border-radius:0 8px 8px 0}
#draw-tools .tool-group>.more svg{width:8px;height:8px;stroke-width:1.2;transform:rotate(90deg)}
#draw-tools .tool-group>.more[aria-expanded=true]{color:var(--ink);background:var(--raised)}
#draw-tools .gap{flex:none;width:24px;height:1px;margin:4px 0;background:var(--edge)}
@container (max-width:630px){
 #periods{display:none}#compact{display:block}
 header{gap:5px;padding:0 6px}
 .group button{height:32px;min-width:40px}
 .plain{gap:6px;padding:0 9px}
 #draw-tools button{height:40px;width:38px}
 #draw-tools .tool-group>.more{width:22px}
 #panel{left:60px;width:calc(100% - 68px)}
 #hint{left:60px}
}
@container (max-width:370px){
 .plain span{display:none}
 #panel .drawing-row{padding-left:min(calc(var(--depth)*6px),10%)}
 #panel .drawing-row>button:first-child{gap:2px;padding:0}
 #panel .folder>button:first-child svg:not(.fold){display:none}
}
</style>
<header><span id="periods" class="group" role="group" aria-label="Timeframe"></span><select id="compact" aria-label="Timeframe"></select>
<span class="group" role="group" aria-label="Scrolling"><button type="button" id="auto" aria-label="Auto scroll" title="Auto scroll: keep the newest candle in view"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 9h9M8.3 5.5 11.8 9l-3.5 3.500M15 3.500v11"/></svg></button><button type="button" id="shift" aria-label="Chart shift" title="Chart shift: leave room to the right of the newest candle"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3 10.500v4M6.3 8v6.500M9.6 5.500v9"/><path d="M14.8 3.500v11" stroke-dasharray="1.6 2.2"/></svg></button></span>
<button type="button" id="studies" class="plain" aria-label="Indicators"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 13 6.2 8.500l3.3 3 6-7.2"/></svg><span>Indicators</span></button><button type="button" id="scripts" class="plain" aria-label="Scripts" title="Write an indicator in the Rhai script language"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M6.3 5.5 2.8 9l3.5 3.500M11.7 5.5 15.2 9l-3.5 3.5"/></svg><span>Scripts</span></button></header>
<span id="notice" role="status" hidden></span><section id="panel" hidden></section><span id="hint" role="status" hidden></span>
  <div id="draw-tools" role="toolbar" aria-label="Drawing tools" data-expanded="false">
    <button type="button" id="draw-tools-toggle" aria-expanded="false" aria-controls="draw-tools-body" aria-pressed="false" aria-label="Show drawing tools" title="Show drawing tools"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="m3.2 14.8.9-3.5 7.5-7.5 2.6 2.6-7.5 7.5-3.5.9Z"/><path d="m10.7 4.7 2.6 2.6M3.9 11.7l2.4 2.4"/></svg></button>
    <div id="draw-tools-body" hidden>
    <!-- One button for each group of tools. The chart makes them from the
         list the engine gives. A group with more than one tool gets a small
         arrow that opens the list of its tools. -->
    <span id="draw-groups"></span>
    <span class="gap" role="separator"></span>
    <button type="button" id="draw-keep" aria-pressed="false" aria-label="Keep the tool on" title="Keep the tool on: draw many in a row. Esc stops."><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3.2 14.8 4 11.6l7.4-7.4 2.4 2.4L6.4 14l-3.2.8Z"/><rect x="10.6" y="12" width="5.2" height="3.8" rx="0.7"/><path d="M11.9 12v-1a1.3 1.3 0 0 1 2.6 0v1"/></svg></button>
    <button type="button" id="draw-magnet" aria-pressed="false" aria-label="Magnet" title="Magnet: a point jumps to the nearest price of the candle. Hold Ctrl or Cmd to turn it around for one point."><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M4 3.5v5.5a5 5 0 0 0 10 0V3.5h-3v5.5a2 2 0 0 1-4 0V3.5H4Z"/><path d="M4 6.3h3M11 6.3h3"/></svg></button>
    <button type="button" id="draw-lock" aria-pressed="false" aria-label="Lock all drawings" title="Lock all drawings: none can be moved while this is on"><svg viewBox="0 0 18 18" aria-hidden="true"><rect x="4" y="8" width="10" height="7" rx="1"/><path d="M6.2 8V6a2.8 2.8 0 0 1 5.6 0v2"/></svg></button>
    <button type="button" id="draw-hide" aria-pressed="false" aria-label="Hide all drawings" title="Hide all drawings. They are kept, and come back when you press this again or pick a tool."><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M1.8 9S4.6 4.2 9 4.2 16.2 9 16.2 9 13.4 13.8 9 13.8 1.8 9 1.8 9Z"/><circle cx="9" cy="9" r="2.2"/></svg></button>
    <button type="button" id="draw-all-toggle" aria-expanded="false" aria-controls="panel" aria-label="List of all drawings" title="List of all drawings: select one, hide one, lock one or delete one"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M7 4.5h8.5M7 9h8.5M7 13.5h8.5"/><circle class="dot" cx="3.3" cy="4.5" r="1.2"/><circle class="dot" cx="3.3" cy="9" r="1.2"/><circle class="dot" cx="3.3" cy="13.5" r="1.2"/></svg></button>
    <button type="button" id="draw-clear" aria-label="Delete all drawings" title="Delete all drawings. Undo brings them back." disabled><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3.5 5h11M7 5V3.5h4V5M5 5l.6 9.500h6.800L13 5M7.6 7.8v4.2M10.4 7.8v4.2"/></svg></button>
    <span class="gap" role="separator"></span>
    <button type="button" id="draw-undo" aria-label="Undo" title="Undo (Ctrl+Z)" disabled><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M6.5 3.5 3 7l3.5 3.5"/><path d="M3 7h7.5a4 4 0 0 1 0 8H8"/></svg></button>
    <button type="button" id="draw-redo" aria-label="Redo" title="Redo (Ctrl+Shift+Z)" disabled><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M11.5 3.5 15 7l-3.5 3.5"/><path d="M15 7H7.5a4 4 0 0 0 0 8H10"/></svg></button>
    </div>
  </div>
  <template id="draw-icon-eye"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M1.8 9S4.6 4.2 9 4.2 16.2 9 16.2 9 13.4 13.8 9 13.8 1.8 9 1.8 9Z"/><circle cx="9" cy="9" r="2.2"/></svg></template>
  <template id="draw-icon-eye-off"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3.5 6.5C2.4 7.7 1.8 9 1.8 9S4.6 13.8 9 13.8c.9 0 1.7-.2 2.5-.5M7 4.5c.6-.2 1.3-.3 2-.3 4.4 0 7.2 4.8 7.2 4.8s-.7 1.2-1.9 2.4M3 3l12 12"/></svg></template>
  <template id="draw-icon-lock"><svg viewBox="0 0 18 18" aria-hidden="true"><rect x="4" y="8" width="10" height="7" rx="1"/><path d="M6.2 8V6a2.8 2.8 0 0 1 5.6 0v2"/></svg></template>
  <template id="draw-icon-bin"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3.5 5h11M7 5V3.5h4V5M5 5l.6 9.5h6.8L13 5M7.6 7.8v4.2M10.4 7.8v4.2"/></svg></template>
  <!-- The small pictures of the drawing tools. drawings.js copies them into
       the buttons and into the list. The number is the number of the tool. -->
  <template id="draw-icon-1"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M4.2 13.8 13.8 4.2"/><circle cx="3" cy="15" r="1.6"/><circle cx="15" cy="3" r="1.6"/></svg></template>
  <template id="draw-icon-2"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M1.5 9h5.4M11.1 9h5.4"/><circle cx="9" cy="9" r="1.9"/></svg></template>
  <template id="draw-icon-3"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M9 1.5v5.4M9 11.1v5.4"/><circle cx="9" cy="9" r="1.9"/></svg></template>
  <template id="draw-icon-4"><svg viewBox="0 0 18 18" aria-hidden="true"><circle cx="3" cy="14" r="1.6"/><path d="M4.4 13.1 7.6 11"/><circle cx="9" cy="10" r="1.6"/><path d="M10.4 9.1 16.5 5"/></svg></template>
  <template id="draw-icon-5"><svg viewBox="0 0 18 18" aria-hidden="true"><rect x="3" y="4.5" width="12" height="9" rx="0.5"/><circle class="dot" cx="3" cy="4.5" r="1.6"/><circle class="dot" cx="15" cy="13.5" r="1.6"/></svg></template>
  <template id="draw-icon-6"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M4.2 13h9.6l-1.3-1.9V8.3a3.5 3.5 0 0 0-7 0v2.8L4.2 13Z"/><path d="M7.6 15.1a1.5 1.5 0 0 0 2.8 0"/></svg></template>
  <template id="draw-icon-7"><svg viewBox="0 0 18 18" aria-hidden="true"><circle cx="3.5" cy="9" r="1.9"/><path d="M5.6 9h11"/></svg></template>
  <template id="draw-icon-8"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M1.5 16.5 6 12M8.2 9.8l1.6-1.6M12 6l4.5-4.5"/><circle cx="7.1" cy="10.9" r="1.6"/><circle cx="10.9" cy="7.1" r="1.6"/></svg></template>
  <template id="draw-icon-9"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M9 1.5v5.4M9 11.1v5.4M1.5 9h5.4M11.1 9h5.4"/><circle cx="9" cy="9" r="1.9"/></svg></template>
  <template id="draw-icon-10"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M5.5 3.5h11M5.5 7.2h11M5.5 10.8h11M5.5 14.5h11"/><circle class="dot" cx="2.6" cy="3.5" r="1.3"/><circle class="dot" cx="2.6" cy="14.5" r="1.3"/></svg></template>
  <template id="draw-icon-11"><svg viewBox="0 0 18 18" aria-hidden="true"><rect x="3" y="2.5" width="12" height="13" rx="0.6"/><path d="M3 10.6h12M9 8.2V4.6M7.3 6.2 9 4.5l1.7 1.7"/></svg></template>
  <template id="draw-icon-12"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M4 5V4h10v1M9 4v10M7.2 14h3.6"/></svg></template>
  <template id="draw-icon-13"><svg viewBox="0 0 18 18" aria-hidden="true"><rect x="1.8" y="6.2" width="14.4" height="5.6" rx="0.7"/><path d="M4.8 6.2v2.2M7.6 6.2v3M10.4 6.2v2.2M13.2 6.2v3"/></svg></template>
  <template id="draw-icon-14"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.6 12.6 6.4 6.6l3 3.4"/><circle class="dot" cx="2.6" cy="12.6" r="1.2"/><circle class="dot" cx="6.4" cy="6.6" r="1.2"/><circle class="dot" cx="9.4" cy="10" r="1.2"/><path d="M11.5 4h5M11.5 8h5M11.5 12h5"/></svg></template>
  <template id="draw-icon-15"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 10.5 12.5 3.5M3.5 14 16 5.6M5.5 16.5 16.5 9.2"/><circle class="dot" cx="2" cy="10.5" r="1.2"/><circle class="dot" cx="12.5" cy="3.5" r="1.2"/></svg></template>
  <template id="draw-icon-16"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 2.5v13M5 2.5v13M9 2.5v13M15.5 2.5v13"/></svg></template>
  <template id="draw-icon-17"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 15.5 16 2.5M2.5 15.5 16 9M2.5 15.5 9.5 2.5M2.5 15.5H16M2.5 15.5V2.5"/></svg></template>
  <template id="draw-icon-18"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 13.5 5.5 9l2.5 3"/><circle class="dot" cx="2.5" cy="13.5" r="1.2"/><circle class="dot" cx="5.5" cy="9" r="1.2"/><circle class="dot" cx="8" cy="12" r="1.2"/><path d="M10.5 2.5v13M13 2.5v13M16 2.5v13"/></svg></template>
  <template id="draw-icon-19"><svg viewBox="0 0 18 18" aria-hidden="true"><circle cx="9" cy="9" r="2.4"/><circle cx="9" cy="9" r="4.9"/><circle cx="9" cy="9" r="7.4"/></svg></template>
  <template id="draw-icon-20"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M9 9a1.5 1.5 0 0 1 3 0 3 3 0 0 1-6 0 4.5 4.5 0 0 1 9 0 6 6 0 0 1-12 0"/></svg></template>
  <template id="draw-icon-21"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M1.5 13.5a7.5 7.5 0 0 1 15 0M4.2 13.5a4.8 4.8 0 0 1 9.6 0M6.8 13.5a2.2 2.2 0 0 1 4.4 0"/></svg></template>
  <template id="draw-icon-22"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 15.5h13M2.5 15.5l8-12M8.5 15.5a6 6 0 0 0-2.7-5M14 15.5a11.5 11.5 0 0 0-5.1-9.6"/></svg></template>
  <template id="draw-icon-23"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 9 15.5 2.5M2.5 9h13M2.5 9l13 6.5M15.5 2.5v13"/><circle class="dot" cx="2.5" cy="9" r="1.3"/></svg></template>
  <template id="draw-icon-24"><svg viewBox="0 0 18 18" aria-hidden="true"><rect x="2.5" y="2.5" width="13" height="13" rx="0.5"/><path d="M2.5 7h13M2.5 11.5h13M7 2.5v13M11.5 2.5v13"/></svg></template>
  <template id="draw-icon-25"><svg viewBox="0 0 18 18" aria-hidden="true"><rect x="3" y="3" width="12" height="12" rx="0.5"/><path d="M3 15 15 3M3 8.5A6.5 6.5 0 0 1 9.5 15"/><circle class="dot" cx="3" cy="15" r="1.4"/><circle class="dot" cx="15" cy="3" r="1.4"/></svg></template>
  <template id="draw-icon-26"><svg viewBox="0 0 18 18" aria-hidden="true"><rect x="1.8" y="4.5" width="14.4" height="9" rx="0.5"/><path d="M1.8 13.5 16.2 4.5M1.8 8.5A8 5 0 0 1 9.8 13.5"/></svg></template>
  <template id="draw-icon-27"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 15.5 15.5 2.5M2.5 15.5l13-3M2.5 15.5l13-8M2.5 15.5l8-13M2.5 15.5l3-13"/></svg></template>
  <template id="draw-icon-28"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 13.5 5.5 4.5 9 10.5 12.5 4.5 16 13.5M2 13.5 9 10.5l7 3M5.5 4.5h7"/><circle class="dot" cx="2" cy="13.5" r="1.2"/><circle class="dot" cx="5.5" cy="4.5" r="1.2"/><circle class="dot" cx="9" cy="10.5" r="1.2"/><circle class="dot" cx="12.5" cy="4.5" r="1.2"/><circle class="dot" cx="16" cy="13.5" r="1.2"/></svg></template>
  <template id="draw-icon-29"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 11 5.5 3 9 8 12.5 3 16 11M2 11l7-3 7 3"/><circle class="dot" cx="2" cy="11" r="1.2"/><circle class="dot" cx="9" cy="8" r="1.2"/><circle class="dot" cx="16" cy="11" r="1.2"/><text class="dot" x="6.9" y="17" font-size="6.5" font-weight="700">C</text></svg></template>
  <template id="draw-icon-30"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M1.5 14.5 4.3 8.5 6.5 11.5 9 3.5l2.5 8 2.2-3 2.8 6M1.5 11.5h15"/></svg></template>
  <template id="draw-icon-31"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 14 7 5l4 6.5 4.5-8.5M2.5 14 11 11.5M7 5l8.5-2"/><circle class="dot" cx="2.5" cy="14" r="1.2"/><circle class="dot" cx="7" cy="5" r="1.2"/><circle class="dot" cx="11" cy="11.5" r="1.2"/><circle class="dot" cx="15.5" cy="3" r="1.2"/></svg></template>
  <template id="draw-icon-32"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 3.5 6 13.5l3.5-7.3 2.5 4.8M2.5 3.5 16 8.3M6 13.5l10-3.8"/></svg></template>
  <template id="draw-icon-33"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M1.5 15.5l3-6 2 3 3-6 2 3 3-6.5 2 3"/><circle class="dot" cx="4.5" cy="9.5" r="1.1"/><circle class="dot" cx="9.5" cy="6.5" r="1.1"/><circle class="dot" cx="14.5" cy="3" r="1.1"/></svg></template>
  <template id="draw-icon-34"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 15.5l3-4 2.5 2 3.5-5 2 2.5 3-4"/><text class="dot" x="2.2" y="6.5" font-size="6.5" font-weight="700">1</text><text class="dot" x="12" y="5.5" font-size="6.5" font-weight="700">5</text></svg></template>
  <template id="draw-icon-35"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 9.5l4 5.5 4-4 5 5"/><text class="dot" x="2" y="6" font-size="6.5" font-weight="700">A</text><text class="dot" x="11.5" y="6" font-size="6.5" font-weight="700">C</text></svg></template>
  <template id="draw-icon-36"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 9l3 6.5 3-5 3 4 2.5-3 2.5 2"/><text class="dot" x="2" y="6" font-size="6.5" font-weight="700">A</text><text class="dot" x="11.5" y="6" font-size="6.5" font-weight="700">E</text></svg></template>
  <template id="draw-icon-37"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 15.5l4.5-6 4 3.5 4.5-5"/><text class="dot" x="1.2" y="6" font-size="6.5" font-weight="700">W</text><text class="dot" x="11.8" y="6" font-size="6.5" font-weight="700">Y</text></svg></template>
  <template id="draw-icon-38"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 15.5l3-5 2.5 3 3-4.5 2.5 3 3-4.5"/><text class="dot" x="1.2" y="6" font-size="6.5" font-weight="700">W</text><text class="dot" x="11.8" y="6" font-size="6.5" font-weight="700">Z</text></svg></template>
  <template id="draw-icon-39"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 11.5 12.5 3M5.5 15 16 6.5"/><path d="M3.8 13.2 14.2 4.8" stroke-dasharray="1.5 2.2"/></svg></template>
  <template id="draw-icon-40"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 8 15.5 2.5M2.5 15.5 15.5 10"/><path d="M2.5 11.8 15.5 6.2" stroke-dasharray="1.5 2.2"/></svg></template>
  <template id="draw-icon-41"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3 4.5h12M3 14.5 15 9.5"/><circle class="dot" cx="3" cy="14.5" r="1.3"/><circle class="dot" cx="15" cy="9.5" r="1.3"/></svg></template>
  <template id="draw-icon-42"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3 3.5 15 7M3 14.5 15 11"/><circle class="dot" cx="3" cy="3.5" r="1.3"/><circle class="dot" cx="15" cy="7" r="1.3"/><circle class="dot" cx="15" cy="11" r="1.3"/></svg></template>
  <template id="draw-icon-43"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 11.5 16.5 4.25M6.5 4 11.5 1.5M8.5 13.5 16.5 9.5M6.5 4l2 9.5"/><circle class="dot" cx="2" cy="11.5" r="1.3"/></svg></template>
  <template id="draw-icon-44"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 11.5 16.5 4.25M6.5 4 11.5 1.5M8.5 13.5 16.5 9.5M6.5 4l2 9.5"/><text class="dot" x="11.2" y="17" font-size="6.5" font-weight="700">S</text></svg></template>
  <template id="draw-icon-45"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 11.5 16.5 4.25M6.5 4 11.5 1.5M8.5 13.5 16.5 9.5M6.5 4l2 9.5"/><text class="dot" x="11.2" y="17" font-size="6.5" font-weight="700">M</text></svg></template>
  <template id="draw-icon-46"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2 11.5 16.5 4.25M6.5 4 11.5 1.5M8.5 13.5 16.5 9.5M6.5 4l2 9.5"/><text class="dot" x="11.2" y="17" font-size="6.5" font-weight="700">I</text></svg></template>
  <template id="draw-icon-47"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 12.5c1.5-4.5 3.5-4.5 4.5-1.5s2.5 3 4-1 2.5-5 4.5-5.5"/></svg></template>
  <template id="draw-icon-48"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3.5 12c2.5-5 4 1.5 6-1.5s2.5-4 5-4.5" style="stroke-width:4.6;opacity:.5"/></svg></template>
  <template id="draw-icon-49"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3.5 14.5 14 4M8.6 3.6h5.8v5.8"/></svg></template>
  <template id="draw-icon-50"><svg viewBox="0 0 18 18" aria-hidden="true"><circle cx="9" cy="9" r="6.5"/><circle class="dot" cx="9" cy="9" r="1.2"/></svg></template>
  <template id="draw-icon-51"><svg viewBox="0 0 18 18" aria-hidden="true"><ellipse cx="9" cy="9" rx="7.3" ry="4.2" transform="rotate(-25 9 9)"/></svg></template>
  <template id="draw-icon-52"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M9 3 15.5 14.5h-13Z"/></svg></template>
  <template id="draw-icon-53"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M5.2 15.6 1.9 9.9 12.8 3.6 16.1 9.3Z"/></svg></template>
  <template id="draw-icon-54"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 13.5 6.5 6.5l4 5 4.5-7.3M11.7 4h3.3v3.3"/><circle class="dot" cx="2.5" cy="13.5" r="1.2"/><circle class="dot" cx="6.5" cy="6.5" r="1.2"/><circle class="dot" cx="10.5" cy="11.5" r="1.2"/></svg></template>
  <template id="draw-icon-55"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3 12.5 5.5 4.5 12 3l3.5 6-4.5 6Z"/><circle class="dot" cx="3" cy="12.5" r="1.2"/><circle class="dot" cx="5.5" cy="4.5" r="1.2"/><circle class="dot" cx="12" cy="3" r="1.2"/><circle class="dot" cx="15.5" cy="9" r="1.2"/><circle class="dot" cx="11" cy="15" r="1.2"/></svg></template>
  <template id="draw-icon-56"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 13.5a6.5 8.5 0 0 1 13 0"/><circle class="dot" cx="2.5" cy="13.5" r="1.3"/><circle class="dot" cx="15.5" cy="13.5" r="1.3"/></svg></template>
  <template id="draw-icon-57"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 13.5Q8 -1.5 15.5 9.5"/><circle class="dot" cx="2.5" cy="13.5" r="1.3"/><circle class="dot" cx="15.5" cy="9.5" r="1.3"/><circle class="dot" cx="8.5" cy="5" r="1.3"/></svg></template>
  <template id="draw-icon-58"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3 15.5 15.5 6.5"/><circle class="dot" cx="4.5" cy="3.2" r="1.1"/><path d="M4.5 6v4.5"/></svg></template>
  <template id="draw-icon-59"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 14.5h13M2.5 14.5 13.5 3.5"/><path d="M9 14.5a6.5 6.5 0 0 0-1.9-4.6"/></svg></template>
  <template id="draw-icon-60"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3 2.5v13M7 2.5v13M11 2.5v13M15 2.5v13"/></svg></template>
  <template id="draw-icon-61"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M1.5 13a3.75 3.75 0 0 1 7.5 0 3.75 3.75 0 0 1 7.5 0"/></svg></template>
  <template id="draw-icon-62"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M1.5 9c2-6.5 5-6.5 7.5 0s5.5 6.5 7.5 0"/></svg></template>
  <template id="draw-icon-63"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3 3h12M3 15h12M9 5.5v7M7 7.3l2-2 2 2M7 10.7l2 2 2-2"/></svg></template>
  <template id="draw-icon-64"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M3 3v12M15 3v12M5.5 9h7M7.3 7l-2 2 2 2M10.7 7l2 2-2 2"/></svg></template>
  <template id="draw-icon-65"><svg viewBox="0 0 18 18" aria-hidden="true"><path class="dot" d="M2.5 15.5 8.2 6.7 6.4 4.9 15.5 2.5 13.1 11.6 11.3 9.8Z"/></svg></template>
  <template id="draw-icon-66"><svg viewBox="0 0 18 18" aria-hidden="true"><path class="dot" d="M9 2.5 14.5 9h-3.3v6.5H6.8V9H3.5Z"/></svg></template>
  <template id="draw-icon-67"><svg viewBox="0 0 18 18" aria-hidden="true"><path class="dot" d="M9 15.5 14.5 9h-3.3V2.5H6.8V9H3.5Z"/></svg></template>
  <template id="draw-icon-68"><svg viewBox="0 0 18 18" aria-hidden="true"><rect x="3.5" y="2.5" width="11" height="9.5" rx="1"/><path d="M6 5.8h6M6 8.7h3.5M7 12l2 3.5 2-3.5"/></svg></template>
  <template id="draw-icon-69"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M9 16s5-5.2 5-8.8a5 5 0 0 0-10 0C4 10.8 9 16 9 16Z"/><circle cx="9" cy="7.2" r="1.8"/></svg></template>
  <template id="draw-icon-70"><svg viewBox="0 0 18 18" aria-hidden="true"><rect x="5.5" y="2.5" width="10" height="7" rx="1"/><path d="M8 9.5 3 15"/><circle class="dot" cx="2.7" cy="15.3" r="1.2"/><path d="M8 6h5"/></svg></template>
  <template id="draw-icon-71"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 15.5 6 12M6 12V5h9.5v7Z"/><path d="M8.5 8.5h4.5"/></svg></template>
  <template id="draw-icon-72"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M4.5 16V2.5M4.5 3l9 3.5-9 3.5"/></svg></template>
  <template id="draw-icon-73"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 12.5C4.5 2 8 2 9 9s4.5 7 6.5-3.5"/><circle class="dot" cx="2.5" cy="12.5" r="1.2"/><circle class="dot" cx="15.5" cy="5.5" r="1.2"/></svg></template>
  <template id="draw-icon-folder"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M2.5 5.2v8.3a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1V7.2a1 1 0 0 0-1-1H8.8L7.3 4.2H3.5a1 1 0 0 0-1 1Z"/></svg></template>
  <template id="draw-icon-pencil"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="m3.2 14.8.9-3.5 7.5-7.5 2.6 2.6-7.5 7.5-3.5.9Z"/><path d="m10.7 4.7 2.6 2.6M3.9 11.7l2.4 2.4"/></svg></template>
  <template id="draw-icon-plus"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="M9 4v10M4 9h10"/></svg></template>
  <template id="draw-icon-close"><svg viewBox="0 0 18 18" aria-hidden="true"><path d="m5 5 8 8M13 5l-8 8"/></svg></template>
  <template id="draw-icon-more"><svg viewBox="0 0 8 8" aria-hidden="true"><path d="M1.5 5.2 4 2.8l2.5 2.4"/></svg></template>
`;

// The timeframes a chart offers when the page does not pick its own.
// Others in the list are ones the user made, and the list can remove them.
const STANDARD = [60000,300000,900000,3600000,14400000,86400000];
const DAY = 86400000;
// A timeframe as short text: 7m, 4h, 1d.
function timeframeName(ms) {
  const unit=[86400000,3600000,60000,1000,1].find(u=>ms%u===0);
  return ms/unit+({86400000:'d',3600000:'h',60000:'m',1000:'s',1:'ms'})[unit];
}

export function mountControls(host, chart, engine, signal, options = {}) {
  const ui = host.attachShadow({mode:'open'});
  ui.innerHTML = markup;
  const get = id => ui.getElementById(id);
  const rail = id => get('draw-'+id);
  const panel = get('panel');
  const button = (label, action, kind) => {
    const el = document.createElement('button');
    el.type = 'button';
    el.textContent = label;
    el.onclick = action;
    if (kind) el.className = kind;
    return el;
  };
  const icon = id => rail('icon-'+id).content.firstElementChild.cloneNode(true);
  const pressed = (el, value) => el.setAttribute('aria-pressed', String(value));
  const state = () => JSON.parse(engine.drawing_state(matchMedia('(pointer:fine)').matches));
  let owner, lastSelection;
  function close() {
    owner?.setAttribute('aria-expanded','false');
    owner = null;
    panel.hidden = true;
    panel.replaceChildren();
  }
  function open(anchor, title, wide=false) {
    close();
    owner = anchor;
    anchor?.setAttribute('aria-expanded','true');
    panel.hidden = false;
    panel.classList.toggle('wide',wide);
    panel.scrollTop = 0;
    const row = document.createElement('section');
    row.className = 'head';
    const heading = document.createElement('strong');
    heading.textContent = title;
    const dismiss = button('',close);
    dismiss.append(icon('close'));
    dismiss.title = 'Close';
    dismiss.setAttribute('aria-label','Close');
    row.append(heading,dismiss);
    panel.append(row);
  }
  function field(label, value, type='text', parent=panel) {
    const row = document.createElement('label');
    const el = document.createElement('input');
    el.type = type;
    if (type==='checkbox') el.checked = value;
    else el.value = value;
    row.append(label,el);
    parent.append(row);
    return el;
  }
  function note(text, kind='') {
    const el = document.createElement('small');
    el.textContent = text;
    if (kind) el.className = kind;
    panel.append(el);
    return el;
  }
  // A small picture button. `on` shows a setting that is on, like hidden.
  function tiny(picture, label, title, action, on) {
    const el = button('',action,'tiny');
    el.append(icon(picture));
    el.setAttribute('aria-label',label);
    el.title = title;
    if (on != null) pressed(el,on);
    return el;
  }
  const room = () => Object.assign(document.createElement('span'),{className:'room'});
  function row(className='') {
    const el = document.createElement('section');
    if (className) el.className = className;
    panel.append(el);
    return el;
  }
  function textBox(label, value='', type='text') {
    const el = document.createElement('input');
    el.type = type;
    el.value = value;
    el.setAttribute('aria-label', label);
    return el;
  }
  // Enter in a box does what the main button of the window does.
  const onEnter = (el, action) => el.addEventListener('keydown', e => {
    if (e.key === 'Enter') { e.preventDefault(); action(); }
  });
  function run(action) { action(); chart.invalidate(); }
  // A window is drawn again after a change in it. Put the keyboard focus
  // back on the same place, so a keyboard user does not lose it.
  function redraw(draw) {
    const parts = () => [...panel.querySelectorAll('button,input,select')];
    const at = parts().indexOf(ui.activeElement);
    draw();
    const now = parts();
    if (at >= 0 && now.length) now[Math.min(at, now.length-1)].focus();
  }
  function toggle(id, on) {
    rail('tools-body').hidden = !on;
    rail('tools').dataset.expanded = String(on);
    const el = rail(id);
    el.title = on?'Hide drawing tools':'Show drawing tools';
    el.setAttribute('aria-label',el.title);
    el.setAttribute('aria-expanded',String(on));
    close();
  }
  rail('tools-toggle').onclick = () => toggle('tools-toggle',rail('tools-body').hidden);
  function select(tool) {
    close();
    chart.setTool(tool);
    chart.element.focus({preventScroll:true});
  }
  const groups = chart.drawingTools.map(group=>{
    let current;
    const main = button('',()=>select(chart.activeTool()===current.tool?0:current.tool));
    function show(tool) {
      current = tool;
      main.dataset.draw = tool.tool;
      main.title = tool.name;
      main.setAttribute('aria-label',tool.name);
      main.replaceChildren(icon(tool.tool));
    }
    show(group.tools[0]);
    const row = document.createElement('span');
    row.className='tool-group';
    row.append(main);
    if (group.tools.length>1) {
      const more = button('',()=>{
        if (owner===more) return close();
        open(more,group.name);
        let last;
        for (const t of group.tools) {
          if (t.section && t.section!==last && t.section!==group.name) note(t.section);
          last=t.section;
          const choice = button(t.name,()=>{show(t); select(t.tool);});
          choice.prepend(icon(t.tool));
          choice.title = t.about;
          pressed(choice,t.tool===chart.activeTool());
          panel.append(choice);
        }
      });
      more.className='more';
      more.title=group.name+': show all tools';
      more.setAttribute('aria-label',more.title);
      more.append(icon('more'));
      row.append(more);
    }
    rail('groups').append(row);
    return tool=>{
      const active = tool && group.tools.find(t=>t.tool===tool);
      if (active && current!==active) show(active);
      pressed(main,!!active);
    };
  });
  for (const [key,flag,fn] of [['keep','keepTool','drawing_keep_tool'],['magnet','magnet','drawing_magnet'],
    ['lock','lockAll','drawing_lock_all'],['hide','hideAll','drawing_hide_all']]) {
    rail(key).onclick = ()=>run(()=>engine[fn](!state()[flag]));
  }
  rail('undo').onclick=chart.undo;
  rail('redo').onclick=chart.redo;
  rail('clear').onclick=()=>{close();run(()=>engine.drawing_remove_all());};
  // A folder is a path of names. The list shows each folder once, with
  // the folders in it and then its drawings, each level a step to the right.
  const pathText = path => path.map(part=>part[0]).join('/');
  // Folders that are folded shut. Kept only while the chart is open.
  const folded = new Set();
  function drawings(focusPath) {
    let focusTarget;
    open(rail('all-toggle'),'Drawings');
    const list = JSON.parse(engine.drawing_list());
    if (!list.length) note('No drawings yet.');
    const top = {folders:new Map(), items:[]};
    list.forEach((item,i)=>{
      let node = top;
      item.folder.forEach((part,level)=>{
        const key = part[0];
        if (!node.folders.has(key)) node.folders.set(key,{path:item.folder.slice(0,level+1),folders:new Map(),items:[]});
        node = node.folders.get(key);
      });
      node.items.push([item,i]);
    });
    function indent(el,level) {
      el.classList.add('drawing-row');
      el.style.setProperty('--depth',level);
    }
    function caption(button) {
      const span = document.createElement('span');
      span.className = 'caption';
      span.textContent = button.textContent;
      button.replaceChildren(span);
    }
    const show = (node, level, hiddenAbove) => {
      for (const folder of node.folders.values()) {
        const [, hidden, locked] = folder.path[folder.path.length-1];
        const path = pathText(folder.path);
        const head = row('folder'+(hidden||hiddenAbove?' off':''));
        indent(head, level);
        const open = !folded.has(path);
        const name = button(folder.path[folder.path.length-1][0],()=>{
          if (open) folded.add(path); else folded.delete(path);
          redraw(drawings);
        });
        caption(name);
        if (focusPath === path || focusPath?.startsWith(path+'/')) focusTarget = name;
        const arrow = icon('more');
        arrow.classList.add('fold');
        name.prepend(arrow, icon('folder'));
        name.setAttribute('aria-expanded', String(open));
        name.title = (open ? 'Fold shut ' : 'Open ') + path;
        const change = action => () => {
          const problem = engine.drawing_folder(-1,path,'',action);
          chart.invalidate();
          if (!problem) redraw(drawings);
        };
        head.append(name,
          tiny(hidden?'eye-off':'eye','Hide',hidden?'Show this folder again':'Hide this folder and all in it',change('hide'),hidden),
          tiny('lock','Lock',locked?'Unlock this folder':'Lock this folder and all in it',change('lock'),locked),
          tiny('pencil','Rename','Rename this folder or move it',()=>moveForm({path})),
          room());
        if (open) show(folder, level+1, hidden||hiddenAbove);
      }
      for (const [item,i] of node.items) {
        const line = row(item.folder.some(part=>part[1])?'off':'');
        indent(line, level);
        const pick = action=>{
          run(()=>engine.drawing_list_pick(i,action));
          if (action===1) {close();lastSelection=null;}
          else redraw(drawings);
        };
        const name = button(item.label||item.name,()=>pick(1));
        caption(name);
        name.title = item.label || item.name;
        name.prepend(icon(item.kind));
        // A hidden or locked folder hides or locks all in it. Its drawings
        // show that, and their own button waits until the folder is open again.
        const folderHidden = line.classList.contains('off');
        const folderLocked = item.folder.some(part=>part[2]);
        if (folderHidden) {
          name.disabled = true;
          name.title = 'Its folder is hidden';
        }
        const eye = tiny(item.hidden||folderHidden?'eye-off':'eye','Hide',item.hidden?'Show it again':'Hide it',()=>pick(2),item.hidden||folderHidden);
        const lock = tiny('lock','Lock',item.locked?'Unlock it':'Lock it: it can not be moved',()=>pick(3),item.locked||folderLocked);
        if (folderHidden) { eye.disabled = true; eye.title = 'Its folder is hidden'; }
        if (folderLocked) { lock.disabled = true; lock.title = 'Its folder is locked'; }
        line.append(name, eye, lock,
          tiny('folder','Folder','Put it in a folder',()=>moveForm({index:i,path:pathText(item.folder),label:item.label||item.name})),
          tiny('bin','Delete','Delete it. Undo brings it back.',()=>pick(4)));
      }
    };
    show(top, 0, false);
    focusTarget?.focus();
  }
  // Put one drawing into a folder, or give a folder a new name or place.
  function moveForm({index, path, label}) {
    const one = index != null;
    const short = label?.length > 32 ? label.slice(0,31).trimEnd()+'…' : label;
    open(rail('all-toggle'), one ? 'Put “'+short+'” in a folder' : 'Rename folder');
    const known = new Set();
    for (const item of JSON.parse(engine.drawing_list()))
      item.folder.forEach((_,level)=>known.add(pathText(item.folder.slice(0,level+1))));
    const choices = document.createElement('datalist');
    choices.id = 'folder-paths';
    for (const name of [...known].sort()) choices.append(new Option(name));
    const box = textBox('Folder', path);
    box.placeholder = 'London/Breakouts';
    box.maxLength = 340;
    box.setAttribute('list','folder-paths');
    row('inline').append(box, choices);
    note(one ? 'Pick a folder or type a new name. Use / for a folder in a folder. Leave it empty for no folder.'
      : 'Use / to put it in another folder, like London/Breakouts.');
    const msg = note('', 'error');
    const apply = () => {
      const to = box.value.split('/').map(part=>part.trim()).join('/');
      if (to === path) return drawings(path);
      const problem = engine.drawing_folder(one ? index : -1, one ? '' : path, to, 'move');
      chart.invalidate();
      if (problem) { msg.textContent = problem; return; }
      // A renamed folder keeps its fold and those of its descendants.
      if (!one) {
        for (const key of [...folded]) {
          if (key === path || key.startsWith(path+'/')) {
            folded.delete(key);
            folded.add(to + key.slice(path.length));
          }
        }
      }
      drawings(to);
    };
    onEnter(box, apply);
    panel.append(button(one ? 'Move' : 'Rename', apply, 'primary'));
    box.focus();
    box.select();
  }
  rail('all-toggle').onclick=()=>owner===rail('all-toggle')?close():drawings();
  function edit(d) {
    open(null,d.name);
    const color=field('Color','#'+d.color.toString(16).padStart(6,'0'),'color');
    const width=field('Width',d.width,'number');
    width.min=1; width.max=6;
    const label=field(d.hasText?'Text':'Label',d.label);
    const style=document.createElement('select');
    for (const key of ['Solid','Dashed','Dotted']) style.add(new Option(key));
    style.selectedIndex=d.lineStyle;
    panel.append(style);
    const labels=field('Show labels',d.showLabels,'checkbox');
    const levels=d.hasLevelColors && field('Level colors',d.levelColors,'checkbox');
    const details = title=>{
      const group=document.createElement('details');
      const summary=document.createElement('summary');
      summary.textContent=title;
      group.append(summary);panel.append(group);
      return group;
    };
    const periods=details('Visible timeframes');
    const options=chart.timeframes.map(ms=>[ms,field(timeframeName(ms),!d.onlyBars?.length||d.onlyBars.includes(ms),'checkbox',periods)]);
    const rows=[];
    if (d.hasLevels) {
      const group=details('Fibonacci levels');
      const add=({ratio=0,color=d.color,on=true})=>{
        const line=document.createElement('section');
        group.append(line);
        const enabled=field('Show',on,'checkbox',line);
        const level=field('',ratio,'number',line);
        level.step='any';
        level.setAttribute('aria-label','Level');
        const shade=field('','#'+color.toString(16).padStart(6,'0'),'color',line);
        shade.setAttribute('aria-label','Level color');
        rows.push({enabled,level,shade});
      };
      group.append(button('Add level',()=>add({})));
      d.levelRows.forEach(add);
    }
    const msg=note('');
    panel.append(button('Apply',()=>{
      const bars=options.filter(([,el])=>el.checked).map(([ms])=>ms);
      const ratios=rows.filter(r=>r.enabled.checked).flatMap(r=>[r.level.valueAsNumber,parseInt(r.shade.value.slice(1),16)]);
      if(!bars.length || (d.hasLevels && !ratios.length)){
        msg.textContent='Keep at least one timeframe and one level enabled.';
        return;
      }
      if (!engine.style(parseInt(color.value.slice(1),16),+width.value,label.value,style.selectedIndex,labels.checked,!!levels.checked,bars.length===options.length?[]:bars,ratios)) {
        msg.textContent='Check the levels, width (1–6) and label length (up to 80).';
        return;
      }
      close(); chart.invalidate();
    },'primary'),button('Delete',()=>{chart.removeSelected();close();},'danger'));
  }
  function studies() {
    open(get('studies'),'Indicators and signals',true);
    const current = chart.indicators().rows;
    for (const item of current) {
      const row=document.createElement('section');
      row.append(button(item.name,()=>{
        open(null,item.name,true);
        const inputs=item.inputs.map(i=>{
          const el=field(i.name,i.value,'number');
          el.min=i.least; el.max=i.most; el.step=i.whole?1:'any';
          return el;
        });
        const msg=note('');
        panel.append(button('Apply',()=>{
          if (chart.setInputs(item.id,inputs.map(el=>el.valueAsNumber))) close();
          else msg.textContent='Check the input ranges.';
        },'primary'));
      }),button('Remove',()=>{chart.removeIndicator(item.id);redraw(studies);}));
      panel.append(row);
    }
    if(current.length) note('Select an active study above to change its inputs.');
    templatesPart(current.length>0);
    if(current.length||templates.length) note('Add an indicator','heading');
    for(const script of chart.scripts()) {
      const row=document.createElement('section');
      row.append(button('+ '+script.title+(script.strategy?' · Signals':''),()=>{
        if(chart.addIndicator(script.name)!=null) close();
        else note('Cannot add another study. Remove one and try again.');
      }),button('Code',()=>editor(script)));
      if(script.custom)row.append(button('Delete',()=>{
        if(chart.indicators().rows.some(i=>i.script===script.name))return note('Remove the active study first.');
        if(chart.removeScript(script.name))studies();
      }));
      panel.append(row);
    }
  }
  // Templates: the indicators of a chart under a name, to put on again.
  // The toolbar keeps them while the chart is open. The page can keep them
  // longer: it gets them with the event and gives them back as an option.
  let templates = (Array.isArray(options.indicatorTemplates) ? options.indicatorTemplates : [])
    .filter(t => typeof t?.name === 'string' && t.name.trim() && typeof t.indicators === 'string')
    .map(t => ({name:t.name.trim().slice(0,40), indicators:t.indicators}));
  function keepTemplates(list) {
    templates = list;
    chart.element.dispatchEvent(new CustomEvent('indicatortemplateschange',{detail:templates.map(t=>({...t}))}));
  }
  function templatesPart(any) {
    if (!templates.length && !any) return;
    note('Templates','heading');
    const rows = templates.map((t,index) => {
      const line = row();
      const name = document.createElement('span');
      name.textContent = t.name;
      name.className = 'template-name';
      name.tabIndex = -1;
      const replace = button('Replace',()=>use(t,false));
      const add = button('Add',()=>use(t,true));
      replace.title = 'Take the indicators on the chart off, and put these on';
      add.title = 'Add these to the indicators on the chart';
      line.append(name,replace,add,button('Delete',()=>{
        keepTemplates(templates.filter(other=>other!==t));
        studies();
        // A repeated Enter must never delete the next template.
        const names = panel.querySelectorAll('.template-name');
        const next = names[Math.min(index,names.length-1)];
        (next || panel.querySelector('.head button')).focus();
      }));
      return line;
    });
    const used = note('', 'error');
    let box;
    if (any) {
      box = textBox('Template name');
      box.placeholder = 'Template name';
      box.maxLength = 40;
      const save = button('Save',()=>{
        const name = box.value.trim();
        if (!name) return msg.textContent = 'Type a name first.';
        if (templates.some(t=>t.name===name)) return msg.textContent = 'That name is in use. Pick another one.';
        if (templates.length >= 40) return msg.textContent = 'There are 40 templates. Delete one first.';
        keepTemplates([...templates,{name,indicators:chart.saveIndicators()}]);
        studies();
        panel.querySelector('input[aria-label="Template name"]')?.focus();
      });
      save.title = 'Save the indicators on the chart as a template';
      onEnter(box, save.onclick);
      row('inline').append(box,save);
    }
    const msg = note('', 'error');
    function use(t, add) {
      try {
        chart.restoreIndicators(t.indicators,{add});
        close();
      } catch (error) {
        msg.textContent = '';
        used.textContent = error.message;
      }
    }
    return {rows, box};
  }
  function editor(script) {
    open(get('scripts'),'Rhai script',true);
    const name=field('Name',script?.custom?script.name:'custom');
    const source=document.createElement('textarea');
    source.rows=10;
    source.setAttribute('aria-label','Rhai source');
    source.value=script?.source??'indicator("Midpoint");\nplot((high + low) / 2);';
    panel.append(source);
    const msg=note('Signals mark bars only. Scripts stay in this chart until it closes.');
    panel.append(button('Save and apply',()=>{
      try {
        const key=name.value.trim();
        chart.registerIndicator(key,source.value);
        if (!chart.indicators().rows.some(i=>i.script===key) && chart.addIndicator(key)==null) throw Error('Remove a study first.');
        close();
      } catch(e) {msg.textContent=String(e);}
    },'primary'));
  }
  get('studies').onclick=()=>owner===get('studies')?close():studies();
  get('scripts').onclick=()=>owner===get('scripts')?close():editor();
  get('auto').onclick=()=>chart.setAutoScroll(!chart.scroll().autoScroll);
  get('shift').onclick=()=>chart.setChartShift(!chart.scroll().chartShift);
  // The timeframe buttons, and the same list for a narrow chart. The last
  // button and the last choice open the window for a timeframe of your own.
  // The list has a fixed width, so the long last choice does not make it wider.
  function showTimeframes() {
    const row=get('periods'), list=get('compact');
    row.replaceChildren();
    list.replaceChildren();
    for(const ms of chart.timeframes) {
      const b=button(timeframeName(ms),()=>chart.setTimeframe(ms));
      b.value=ms;
      row.append(b);
      list.add(new Option(timeframeName(ms),ms));
    }
    const more=button('',()=>owner===more?close():customTimeframe(more));
    more.append(icon('plus'));
    more.title='Custom timeframe: candles of any length';
    more.setAttribute('aria-label','Custom timeframe');
    more.dataset.custom='';
    row.append(more);
    list.add(new Option('Custom…','custom'));
    previous=undefined;
    fit();
  }
  // When the timeframe buttons do not fit, the menu takes their place,
  // so Indicators and Scripts stay in view.
  const header=ui.querySelector('header');
  function fit() {
    header.classList.remove('crowded');
    header.classList.toggle('crowded',header.scrollWidth>header.clientWidth+1);
  }
  const sizes=new ResizeObserver(fit);
  sizes.observe(header);
  signal.addEventListener('abort',()=>sizes.disconnect());
  function customTimeframe(anchor) {
    open(anchor,'Custom timeframe');
    const base=chart.timeframes[0];
    const own=chart.timeframes.filter(ms=>ms!==base&&!STANDARD.includes(ms));
    if(own.length) note('Your timeframes','heading');
    for(const ms of own) {
      const line=row();
      const remove=button('Remove',()=>{chart.removeTimeframe(ms);redraw(()=>customTimeframe(anchor));});
      remove.disabled=ms===chart.timeframe();
      remove.title=remove.disabled?'It is shown now. Show another timeframe first.':'Remove '+timeframeName(ms)+' from the list';
      line.append(button(timeframeName(ms),()=>{chart.setTimeframe(ms);close();}),remove);
    }
    const amount=textBox('Length','','number');
    amount.min=1;
    amount.step=1;
    amount.placeholder='Length, like 7';
    const unit=document.createElement('select');
    unit.setAttribute('aria-label','Unit');
    unit.add(new Option('minutes',60000));
    unit.add(new Option('hours',3600000));
    row('inline').append(amount,unit);
    const msg=note('','error');
    const apply=()=>{
      const count=amount.valueAsNumber, ms=count*+unit.value;
      if(Number.isNaN(count)) return msg.textContent='Type a length first.';
      if(!Number.isInteger(count)||count<1||ms>=DAY||ms<base||ms%base){
        msg.textContent=base===60000?'Use whole minutes or hours, less than a day.'
          :'Use a length made of whole '+timeframeName(base)+' candles, less than a day.';
        return;
      }
      chart.addTimeframe(ms);
      chart.setTimeframe(ms);
      close();
    };
    onEnter(amount,apply);
    panel.append(button('Apply',apply,'primary'));
    amount.focus();
  }
  get('compact').onchange=e=>{
    if(e.target.value==='custom'){
      e.target.value=chart.timeframe();
      customTimeframe(e.target);
    } else chart.setTimeframe(+e.target.value);
  };
  chart.element.addEventListener('timeframeschange',showTimeframes,{signal});
  chart.element.addEventListener('pointerdown',()=>{close();lastSelection=null;previous=undefined;},{signal});
  chart.element.addEventListener('keydown',event=>{
    if(event.key==='Escape') close();
    const t=event.altKey && chart.drawingTools.flatMap(g=>g.tools).find(t=>t.code===event.code && t.shift===event.shiftKey);
    if(t){event.preventDefault();select(t.tool);}
  },{signal});
  ui.addEventListener('keydown',e=>{
    if(e.key==='Escape') {
      if (panel.hidden) toggle('tools-toggle',false);
      close();select(0);
    }
  });
  let noticeTimer;
  chart.element.addEventListener('chartalert',event=>{
    get('notice').textContent=event.detail;
    get('notice').hidden=false;
    clearTimeout(noticeTimer);
    noticeTimer=setTimeout(()=>get('notice').hidden=true,6000);
  },{signal});
  signal.addEventListener('abort',()=>clearTimeout(noticeTimer),{once:true});
  let previous;
  showTimeframes();
  return ()=>{
    const scroll=chart.scroll();
    const period=chart.timeframe();
    const raw=engine.drawing_state(false);
    const key=raw+period+scroll.autoScroll+scroll.chartShift;
    if (key===previous) return;
    previous=key;
    const d=JSON.parse(raw);
    for (const group of groups) group(d.tool);
    for(const [id,value] of [['keep',d.keepTool],['magnet',d.magnet],['hide',d.hideAll],['lock',d.lockAll],['tools-toggle',d.tool]]) pressed(rail(id),!!value);
    rail('undo').disabled=!d.canUndo;
    rail('redo').disabled=!d.canRedo;
    rail('clear').disabled=!d.count;
    get('hint').textContent=d.hint;
    get('hint').hidden=!d.tool || !d.hint;
    const selected=d.selected?.index;
    if (selected!=null && selected!==lastSelection && panel.hidden && !d.keepTool && !d.tool) edit(d.selected);
    if (selected==null && !owner) close();
    lastSelection=selected;
    pressed(get('auto'),scroll.autoScroll);
    pressed(get('shift'),scroll.chartShift);
    get('compact').value=period;
    for(const b of get('periods').children) if(b.value) pressed(b,+b.value===period);
  };
}
