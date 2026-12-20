import ChartPanel from './ChartPanel.jsx';

// A server component. It has no 'use client' line, so Next.js runs it on the
// server and sends the result as HTML. The heading and the note below are in
// that HTML. The chart is not: ChartPanel starts it later, in the browser.
export default function Page() {
  return (
    <main>
      <h1>Lemma Charts in Next.js</h1>
      <p className="note">The server made this text. The chart below starts in the browser.</p>
      <ChartPanel />
    </main>
  );
}
