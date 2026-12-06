import { fileURLToPath, URL } from 'node:url';
import { shareViewer } from './share-viewer-plugin';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
import { viteSingleFile } from 'vite-plugin-singlefile';
import { defineConfig } from 'vitest/config';

// Mode "tauri" (vite build --mode tauri) selects the TauriBackend; any other
// mode uses the MockBackend (consolida-core compiled to WASM). Mode
// "prototype" produces the single-file clickable mock-up (prototype.html):
// scripts, styles, fonts and the WASM core are all inlined.
export default defineConfig(({ mode }) => ({
  plugins: [
    react(),
    tailwindcss(),
    shareViewer(),
    ...(mode === 'prototype' ? [viteSingleFile({ removeViteModuleLoader: true })] : []),
  ],
  base: './',
  define: {
    'import.meta.env.VITE_BACKEND': JSON.stringify(mode === 'tauri' ? 'tauri' : 'mock'),
  },
  resolve: {
    alias: [
      { find: '@', replacement: fileURLToPath(new URL('./src', import.meta.url)) },
      // No separate worker file in the single-file mock-up (read on the main thread).
      ...(mode === 'prototype'
        ? [
            {
              find: /^\.\/spawn-worker$/,
              replacement: fileURLToPath(
                new URL('./src/features/import/spawn-worker.prototype.ts', import.meta.url),
              ),
            },
            {
              find: /^\.\/spawn-pdf-worker$/,
              replacement: fileURLToPath(
                new URL('./src/features/export/pdf/spawn-pdf-worker.prototype.ts', import.meta.url),
              ),
            },
          ]
        : []),
    ],
  },
  server: { port: 5173, strictPort: true },
  build: {
    target: 'es2022',
    assetsInlineLimit: mode === 'prototype' ? 100_000_000 : 4096,
    outDir: mode === 'prototype' ? 'dist-prototype' : 'dist',
    sourcemap: false,
    chunkSizeWarningLimit: 1500,
  },
  test: {
    environment: 'node',
    include: ['src/**/*.test.ts', 'src/**/*.test.tsx'],
  },
}));
