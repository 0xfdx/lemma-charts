import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  // Relative addresses, so the built site also works under a sub-path.
  base: './',
  // The package finds its WebAssembly file next to its own script. This
  // makes the dev server load the package as it is. Without it, Vite keeps
  // its own copy of the script, and that copy can be older than the
  // WebAssembly file after a new install.
  optimizeDeps: { exclude: ['lemma-charts'] }
});
