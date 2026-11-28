import type { Backend } from './types';

export * from './types';

let instance: Promise<Backend> | undefined;

/**
 * Returns the backend chosen at build time (`VITE_BACKEND`): `tauri` in the
 * desktop application, `mock` (WASM core) in the browser demo mode.
 */
export function getBackend(): Promise<Backend> {
  instance ??=
    import.meta.env.VITE_BACKEND === 'tauri'
      ? import('./tauri').then((m) => new m.TauriBackend())
      : import('./mock').then((m) => m.createMockBackend());
  return instance;
}
