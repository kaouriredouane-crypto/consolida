import { invoke } from '@tauri-apps/api/core';
import type { AppError } from './generated/AppError';
import type { AppInfo, Backend, DemoSnapshot, Money } from './types';
import { BackendError } from './types';

/** Production backend: typed IPC calls to the Rust shell (allow-listed commands). */
export class TauriBackend implements Backend {
  readonly kind = 'tauri' as const;

  appInfo(): Promise<AppInfo> {
    return command<AppInfo>('app_info');
  }

  allocate(totalCents: Money, weights: readonly string[]): Promise<Money[]> {
    return command<Money[]>('money_allocate', { totalCents, weights });
  }

  demoSnapshot(): Promise<DemoSnapshot> {
    return command<DemoSnapshot>('demo_snapshot');
  }
}

async function command<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(name, args);
  } catch (error) {
    if (isAppError(error)) {
      throw new BackendError(error.code, error.messageKey, error.details ?? undefined);
    }
    throw new BackendError('IPC', 'errors.ipc', String(error));
  }
}

function isAppError(value: unknown): value is AppError {
  return typeof value === 'object' && value !== null && 'code' in value && 'messageKey' in value;
}
