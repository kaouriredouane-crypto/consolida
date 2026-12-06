/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_BACKEND: 'tauri' | 'mock';
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}

declare module 'virtual:share-viewer' {
  /** The single-file share viewer, ready to receive a sealed snapshot. */
  const html: string;
  export default html;
}
