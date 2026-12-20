// The pan and zoom path. Every library is asked to show the same bars at
// the same moment, so each one does the same job.
//
// The path has four parts of the same length:
//   1. pan     slide a window of 300 bars back in time
//   2. zoom    widen the window until all bars are on screen
//   3. pan     slide a window of one fifth of the bars forward
//   4. zoom    narrow the window back to 300 bars at the newest bar
export const NEAR = 300;

/**
 * The window to show at `progress`, a number from 0 to 1 over the whole
 * path. `count` is how many bars are loaded. Returns `{from, to, part}`.
 */
export function windowAt(progress, count) {
  const p = Math.min(Math.max(progress, 0), 1) * 4;
  const part = Math.min(Math.floor(p), 3);
  const t = p - part;
  const near = Math.min(NEAR, count);
  const wide = Math.max(near, Math.floor(count / 5));
  const slide = Math.min(count - near, near * 20);
  if (part === 0) {
    const to = count - slide * t;
    return {from: to - near, to, part};
  }
  if (part === 1) {
    // Widen by the same factor in each step. The right edge moves to the newest bar.
    const size = near * Math.pow(count / near, t);
    const to = count - slide * (1 - t);
    return {from: Math.max(0, to - size), to: Math.max(to, Math.min(count, size)), part};
  }
  if (part === 2) {
    const from = (count - wide) * t;
    return {from, to: from + wide, part};
  }
  const size = wide * Math.pow(near / wide, t);
  return {from: count - size, to: count, part};
}
