import type { Chart, Dispose, Overlay, Plugin, Theme, Viewport } from 'lemma-charts';

/** The plugin, and a function that gives it the newest close price. */
export interface LastCloseLine {
  /** Give this to `chart.use()`. */
  plugin: Plugin;
  /** Call this when the newest close price changes. The line moves on the next frame. */
  setClose: (close: number) => void;
}

/** Turns a colour number like 0x99acc4 into the text "#99acc4" that the canvas wants. */
function css(color: number): string {
  return '#' + color.toString(16).padStart(6, '0');
}

/**
 * A plugin that draws a thin line at the last close price, with a small
 * price label at the left end.
 *
 * A plugin is a function that gets the chart. An overlay is a function
 * that draws on top of the chart with the normal canvas API. The chart
 * calls the overlay each time it draws a frame.
 */
export function lastCloseLine(theme: Theme, decimals = 2): LastCloseLine {
  let close: number | undefined;
  let chart: Chart | undefined;

  const draw: Overlay = (ctx: CanvasRenderingContext2D, view: Chart): void => {
    if (close === undefined) return;
    // `width` and `height` are the size of the candle area in CSS pixels,
    // without the price scale on the right and the time scale at the bottom.
    const area: Viewport = view.viewport();
    // Half a pixel makes a 1 pixel line sharp.
    const y: number = Math.round(view.priceToY(close)) + 0.5;
    // Draw nothing when the price is outside the candle area, or when
    // the chart has no candles yet.
    if (!(y > 0 && y < area.height)) return;

    ctx.strokeStyle = css(theme.text);
    ctx.lineWidth = 1;
    ctx.setLineDash([4, 4]);
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(area.width, y);
    ctx.stroke();

    const text = 'Last close ' + close.toFixed(decimals);
    ctx.font = '11px ui-monospace, monospace';
    ctx.textBaseline = 'middle';
    const left = 64; // leaves room for the drawing button of the toolbar
    ctx.fillStyle = css(theme.text);
    ctx.fillRect(left, y - 9, ctx.measureText(text).width + 12, 18);
    ctx.fillStyle = css(theme.background);
    ctx.fillText(text, left + 6, y);
    // The chart saves and restores the canvas state around this call.
    // So the colours and the dash pattern do not leak into other overlays.
  };

  const plugin: Plugin = (target: Chart): Dispose => {
    chart = target;
    const remove: Dispose = target.addOverlay(draw);
    // The chart calls this clean-up function in `chart.destroy()`.
    return () => {
      remove();
      chart = undefined;
    };
  };

  return {
    plugin,
    setClose(value: number): void {
      close = value;
      // The price lives outside the chart. So the chart must be told to draw again.
      chart?.invalidate();
    }
  };
}
