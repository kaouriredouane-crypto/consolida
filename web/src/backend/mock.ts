import init, { appInfo, allocateLargestRemainder, demoSnapshot } from '@/wasm/pkg/consolida_core';
import wasmUrl from '@/wasm/pkg/consolida_core_bg.wasm?url';
import type { AppError } from './generated/AppError';
import type { AppInfo, Backend, DemoSnapshot, Money } from './types';
import { BackendError } from './types';

/**
 * Browser demo backend: consolida-core compiled to WebAssembly, with
 * in-memory demo data (ARCHITECTURE §1). Used by `pnpm dev:web`, the
 * Playwright tests and, later, the share viewer.
 *
 * The WASM module must be initialised before use (see `createMockBackend`).
 */
export class MockBackend implements Backend {
  readonly kind = 'mock' as const;

  appInfo(): Promise<AppInfo> {
    return call(() => JSON.parse(appInfo()) as AppInfo);
  }

  allocate(totalCents: Money, weights: readonly string[]): Promise<Money[]> {
    return call(() => JSON.parse(allocateLargestRemainder(totalCents, [...weights])) as Money[]);
  }

  demoSnapshot(): Promise<DemoSnapshot> {
    return call(() => JSON.parse(demoSnapshot()) as DemoSnapshot);
  }
}

function call<T>(fn: () => T): Promise<T> {
  try {
    return Promise.resolve(fn());
  } catch (error) {
    return Promise.reject(toBackendError(error));
  }
}

/** The WASM core throws errors whose message is a serialized `AppError`. */
function toBackendError(error: unknown): BackendError {
  const message = error instanceof Error ? error.message : String(error);
  try {
    const parsed = JSON.parse(message) as Partial<AppError>;
    if (typeof parsed.code === 'string' && typeof parsed.messageKey === 'string') {
      return new BackendError(parsed.code, parsed.messageKey, parsed.details ?? undefined);
    }
  } catch {
    // Not a serialized AppError: fall through.
  }
  return new BackendError('CORE', 'errors.core', message);
}

/** Loads the WASM core (served locally by Vite, never from a CDN). */
export async function createMockBackend(): Promise<MockBackend> {
  await init({ module_or_path: wasmUrl });
  return new MockBackend();
}
