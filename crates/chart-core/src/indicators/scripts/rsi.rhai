// Relative strength index, from 0 to 100. In its own pane.
indicator("RSI");
pane(0, 100);
let length = input("Length", 14, 2, 500);

// How much the closing price rose or fell from one bar to the next.
let step = change(close);
let rise = rma(max(step, 0), length);
let fall = rma(max(-step, 0), length);

// The part of the moves that went up. A price that did not move at all
// sits in the middle.
plot(pick(above(rise + fall, 0), 100 * rise / (rise + fall), 50));
level(70);
level(30);
