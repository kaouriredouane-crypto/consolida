import { fileURLToPath, URL } from 'node:url';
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
    ...(mode === 'prototype' ? [viteSingleFile({ removeViteModuleLoader: true })] : []),
  ],
  base: './',
  define: {
    'import.meta.env.VITE_BACKEND': JSON.stringify(mode === 'tauri' ? 'tauri' : 'mock'),
  },
  resolve: {
    alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) },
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
