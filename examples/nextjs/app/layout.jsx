import './globals.css';

export const metadata = { title: 'Lemma Charts in Next.js' };

// The frame around every page. It runs on the server.
export default function RootLayout({ children }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
