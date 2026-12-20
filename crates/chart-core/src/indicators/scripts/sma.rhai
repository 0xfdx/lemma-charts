// Simple moving average: the mean of the last closing prices.
indicator("SMA");
let length = input("Length", 20, 2, 500);
plot(sma(close, length));
