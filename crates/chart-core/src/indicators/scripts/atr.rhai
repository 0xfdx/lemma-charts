// Average true range: how far the price moves in one bar, on average. In its own pane.
indicator("ATR");
pane();
let length = input("Length", 14, 1, 500);

// The range of a bar, with the jump from the close of the bar before.
let before = close[1];
let range = max(high - low, max(abs(high - before), abs(low - before)));
plot(rma(range, length));
