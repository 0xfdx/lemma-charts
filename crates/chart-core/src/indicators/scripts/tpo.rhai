// Market profile (TPO): for each UTC day, one block for each period the price spent at a price. Yellow marks the price visited most.
indicator("TPO Market Profile");
let minutes = input("Period minutes", 30, 1, 1440);
let rows = input("Rows", 36, 4, 120);
let area = input("Value area %", 70, 1, 100);
time_profile(minutes, rows, area);
