'use client';
// The line above makes this a client component. Next.js still draws it once
// on the server to make the first HTML, and then runs it again in the
// browser. Only in the browser do the buttons work and do effects run.

import { useState } from 'react';
import LemmaChart from './LemmaChart.jsx';
import { SYMBOLS } from './feed.js';

export default function ChartPanel() {
  const [shown, setShown] = useState(true);
  const [symbol, setSymbol] = useState(SYMBOLS[0].id);
  const [narrow, setNarrow] = useState(false);
  const [count, setCount] = useState(0);

  return (
    <>
      <div className="bar">
        <button data-testid="toggle" onClick={() => setShown(value => !value)}>
          {shown ? 'Remove chart' : 'Show chart'}
        </button>
        <label>
          Symbol{' '}
          <select data-testid="symbol" value={symbol} onChange={event => setSymbol(event.target.value)}>
            {SYMBOLS.map(item => <option key={item.id}>{item.id}</option>)}
          </select>
        </label>
        <button data-testid="size" onClick={() => setNarrow(value => !value)}>
          {narrow ? 'Full width' : 'Narrow'}
        </button>
        <span><output data-testid="count">{count}</output> candles</span>
      </div>
      <div className="frame" style={{ width: narrow ? '60%' : '100%' }}>
        {shown && <LemmaChart symbol={symbol} onCount={setCount} />}
      </div>
    </>
  );
}
