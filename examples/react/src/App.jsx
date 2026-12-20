import { useState } from 'react';
import LemmaChart from './LemmaChart.jsx';
import { SYMBOLS } from './feed.js';

export default function App() {
  const [shown, setShown] = useState(true);
  const [symbol, setSymbol] = useState(SYMBOLS[0].id);
  const [narrow, setNarrow] = useState(false);
  const [count, setCount] = useState(0);

  return (
    <main>
      <h1>Lemma Charts in React</h1>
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
    </main>
  );
}
