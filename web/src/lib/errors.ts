import type { TFunction } from 'i18next';
import { BackendError } from '@/backend';

/** Translated message of an error returned by the core. */
export function errorMessage(t: TFunction, error: unknown): string {
  if (error instanceof BackendError) {
    const text = (t as unknown as (k: string) => string)(error.messageKey);
    return text === error.messageKey ? (t as unknown as (k: string) => string)('errors.internal') : text;
  }
  return (t as unknown as (k: string) => string)('errors.internal');
}

export function errorCode(error: unknown): string | null {
  return error instanceof BackendError ? error.code : null;
}

/** Delay (ms) carried by AUTH_FAILED / THROTTLED errors. */
export function retryAfterMs(error: unknown): number {
  if (!(error instanceof BackendError) || !error.details) return 0;
  const value = Number.parseInt(error.details, 10);
  return Number.isFinite(value) ? value : 0;
}
