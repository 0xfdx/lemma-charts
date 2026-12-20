// The live chart on the home page. The page shows a picture first. The
// chart replaces it once the page is idle, so text and links never wait.
const stage = document.getElementById('stage');
const status = document.getElementById('live-status');
// A visitor who asked the browser to save data keeps the picture.
const saveData = navigator.connection?.saveData === true;

if (stage && !saveData) {
  const begin = () => start().catch(error => {
    status.textContent = 'The live chart could not start here. The picture stays.';
    console.warn(error);
  });
  if ('requestIdleCallback' in window) requestIdleCallback(begin, {timeout: 2500});
  else setTimeout(begin, 600);
} else if (status) {
  status.textContent = 'A picture of the chart. Open the playground for the live one.';
}

async function start() {
  const {createChart} = await import('../index.js');
  // Made-up candles. The same seed always gives the same candles.
  let seed = 587, price = 140, time = Date.UTC(2026, 0, 5, 12);
  const random = () => (seed = seed * 16807 % 2147483647) / 2147483647;
  const rows = Array.from({length: 3000}, (_, i) => {
    const open = price;
    price = open + (140 - open) * 0.006 + (random() - 0.5) * 1.7;
    return {time: time - (2999 - i) * 60_000, open, high: Math.max(open, price) + random() * 0.4,
      low: Math.min(open, price) - random() * 0.4, close: price, volume: random() * 850};
  });
  const live = document.getElementById('live');
  const chart = await createChart(live, {
    label: 'Live candlestick chart with made-up prices',
    forceWebGL: location.search.includes('webgl'),
    theme: {background: 0x0c1017, grid: 0x202935, up: 0x51dec3, down: 0xff7981, crosshair: 0x99aabb, text: 0x99acc4},
    data: rows
  });
  chart.addIndicator('sma');
  chart.addIndicator('volume');
  // Wait one frame so the chart is drawn before the picture goes.
  await new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
  stage.querySelector('img')?.remove();
  status.textContent = 'Live chart · made-up prices';

  let last = rows[rows.length - 1], timer = null, updates = 0;
  const play = document.getElementById('live-play');
  play.hidden = false;
  play.addEventListener('click', () => {
    if (timer) {
      clearInterval(timer);
      timer = null;
    } else {
      timer = setInterval(() => {
        const close = last.close + (random() - 0.5) * 0.9;
        last = ++updates % 8 === 0
          ? {time: last.time + 60_000, open: last.close, high: Math.max(last.close, close), low: Math.min(last.close, close), close, volume: 40}
          : {...last, high: Math.max(last.high, close), low: Math.min(last.low, close), close, volume: last.volume + 40};
        chart.update(last);
      }, 400);
    }
    play.textContent = timer ? 'Stop prices' : 'Start prices';
    play.setAttribute('aria-pressed', String(!!timer));
  });
  globalThis.home = chart;
}
