// Stochastic: where the close sits between the lowest and the highest price of the last bars, from 0 to 100. In its own pane.
indicator("Stoch");
pane(0, 100);
let length = input("Length", 14, 1, 500);
let smooth = input("Smooth", 3, 1, 100);
let slow = input("Signal", 3, 1, 100);

let bottom = lowest(low, length);
let top = highest(high, length);
let fast = sma(100 * (close - bottom) / (top - bottom), smooth);

plot(fast, "%K");
plot(sma(fast, slow), "%D");
level(80);
level(20);
