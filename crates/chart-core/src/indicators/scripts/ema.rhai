// A moving average that follows the newest prices more closely.
indicator("EMA");
let length = input("Length", 20, 2, 500);
plot(ema(close, length));
