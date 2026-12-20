// Bollinger Bands: a moving average with a band over it and one under it.
indicator("BB");
let length = input("Length", 20, 2, 500);
let width = input("Width", 2.0, 0.1, 10);

let middle = sma(close, length);
// How far the last closing prices are spread around their mean.
let off = stdev(close, length) * width;

plot(middle, "Middle", "#fb923c");
plot(middle + off, "Upper", "#38bdf8");
plot(middle - off, "Lower", "#38bdf8");
