// Mark crossings of two exponential moving averages.
strategy("MA cross");
let fast = input("Fast", 10, 2, 200);
let slow = input("Slow", 30, 3, 400);
let a = ema(close, fast);
let b = ema(close, slow);
signal("Cross up", cross_up(a,b));
signal("Cross down", cross_down(a,b));
plot(a,"Fast");
plot(b,"Slow");
