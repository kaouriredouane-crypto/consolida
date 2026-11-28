import { defineConfig } from 'vite';
import { viteSingleFile } from 'vite-plugin-singlefile';

// The share viewer is shipped as ONE self-contained HTML file (ARCHITECTURE §8).
export default defineConfig({
  plugins: [viteSingleFile()],
  base: './',
  build: { target: 'es2022' },
});
