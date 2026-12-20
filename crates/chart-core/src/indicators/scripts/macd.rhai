// MACD: the gap between a fast and a slow moving average. In its own pane.
indicator("MACD");
pane();
let fast = input("Fast", 12, 2, 200);
let slow = input("Slow", 26, 2, 400);
let smooth = input("Signal", 9, 2, 100);

let gap = ema(close, fast) - ema(close, slow);
let signal = ema(gap, smooth);

// The bars show how far the gap is from its own average.
histogram(gap - signal, "Histogram");
plot(gap, "MACD");
plot(signal, "Signal");
level(0);
