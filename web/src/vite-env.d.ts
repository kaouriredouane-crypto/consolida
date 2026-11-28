/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_BACKEND: 'tauri' | 'mock';
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
