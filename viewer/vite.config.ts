import { defineConfig } from 'vite';
import { viteSingleFile } from 'vite-plugin-singlefile';

// The share viewer is shipped as ONE self-contained HTML file (ARCHITECTURE §8):
// scripts, styles and the Inter font are inlined; nothing is loaded from a network.
export default defineConfig({
  plugins: [viteSingleFile()],
  base: './',
  build: { target: 'es2022', assetsInlineLimit: 1_000_000 },
});
