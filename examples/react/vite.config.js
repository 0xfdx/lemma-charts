import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  // Relative addresses, so the built site also works under a sub-path.
  base: './',
  // The package finds its WebAssembly file next to its own script. With
  // this setting Vite's dev server leaves the package as it is. Vite 7 can
  // not find the file without it. Vite 8 can, and the setting does no harm.
  optimizeDeps: { exclude: ['lemma-charts'] }
});
