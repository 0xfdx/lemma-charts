# Drawing tools

Lemma Charts has {{tool_count}} drawing tools in {{group_count}} groups. They are part of the chart. There is nothing extra to install.

## Draw on the chart

1. Press the pencil button to open the toolbar.
2. Press a group to use its first tool. Press the small arrow beside it to pick another tool of that group.
3. Click on the chart to place the points. Most tools need two clicks. Some need one or three. A path or a polyline takes as many as you like: press Enter or double-click to end it.
4. Press Esc to go back to the pointer.

On a touch screen, tap in place of click.

While you draw:

- Hold **Shift** to snap a line to level, upright or 45 degrees.
- Turn on the **magnet** to make each point jump to the nearest open, high, low or close of the candle.
- Turn on **keep the tool on** to draw many of the same kind in a row.

## Change a drawing

Select a drawing with a click. A small panel opens. There you can change:

- the color, the width and the line style (solid, dashed or dotted),
- the text label,
- the levels of a Fibonacci tool and the color of each level,
- on which timeframes the drawing is shown.

Drag a drawing to move it. Drag one of its end points to reshape it. Hold Alt while you drag to move a copy and leave the first one in place. The arrow keys move a selected drawing in small steps. Delete removes it. Ctrl+Z (Cmd+Z on a Mac) takes back the last change.

The list button shows all drawings. There you can hide, lock or delete each one. Two more buttons lock or hide all of them at once.

The folder button of a drawing puts it in a folder. Type a name, or `London/Breakouts` for a folder in a folder. Leave the name empty to take the drawing out of its folder. A folder has its own buttons to hide or lock all of its drawings, and a pencil button to rename it. Press the name of a folder to fold it shut or open it again. A folder goes away when no drawing is in it.

## Save and load

Your app decides where drawings are kept. The chart gives you one JSON string and takes it back later.

```js
// Save
localStorage.setItem('drawings:' + symbol, chart.saveDrawings());

// Load, after the candles of that symbol are in
const saved = localStorage.getItem('drawings:' + symbol);
if (saved) chart.restoreDrawings(saved);
```

Keep one set for each instrument. A drawing is tied to times and prices, so it belongs to one price history.

`restoreDrawings` returns `false` and changes nothing if the text is not a valid file. Files saved by older versions of the library still load.

The saved text is easy to read. Each drawing is one row:

```json
{"version":2,"drawings":[
[1,1767225600000,101.2,1767229200000,103.8,3718648,1,"",0,true,0,0,true,false,false,[],false,false,[],[]]
]}
```

The first number is the tool number from the lists below. Then come the time and price of the first point and of the second point, the color, the width and the label.

A drawing in a folder has one more item at the end of its row: `{"v":1,"path":[["London",false,false],["Breakouts",false,false]]}`. Each folder is its name, whether it is hidden and whether it is locked. Version 0.2.1 and older can not read a file with folders.

## Price alerts

The **Alert** tool puts a level on the chart. When the price reaches it, the chart fires an event:

```js
chart.element.addEventListener('chartalert', event => {
  showToast(event.detail); // the message, as text
});
```

The chart only tells your app. Sending a notification is up to you.

## Use your own toolbar

Hide the built-in one with `controls: false` and build buttons from the list the chart gives you:

```js
for (const group of chart.drawingTools) {
  for (const tool of group.tools) {
    addButton(tool.name, () => chart.setTool(tool.tool));
  }
}
chart.setTool(0); // back to the pointer
```

`chart.undo()`, `chart.redo()`, `chart.removeSelected()` and `chart.setMagnet(on)` do what the buttons of the built-in toolbar do.

## All tools

The number is what `setTool` takes and what a saved file holds.

{{tool_lists}}
