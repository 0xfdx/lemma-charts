// Mark closes outside the previous range.
strategy("Breakout");
let length = input("Length", 20, 2, 500);
let top = highest(high,length)[1];
let bottom = lowest(low,length)[1];
signal("Above range",above(close,top));
signal("Below range",below(close,bottom));
plot(top,"High");
plot(bottom,"Low");
