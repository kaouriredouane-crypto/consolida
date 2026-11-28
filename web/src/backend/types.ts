import type { AppInfo } from './generated/AppInfo';
import type { Money } from './generated/Money';

export type { AppInfo, Money };

/** Where the business core runs. */
export type BackendKind = 'tauri' | 'mock';

/**
 * Single entry point between the interface and the business core
 * (ARCHITECTURE §9). The interface performs no business computation: it
 * calls the backend and only displays the results.
 */
export interface Backend {
  readonly kind: BackendKind;
  /** Identity of the running core. */
  appInfo(): Promise<AppInfo>;
  /**
   * Splits an amount (cents) proportionally to decimal weights with the
   * largest remainder method. The parts always sum to the total.
   */
  allocate(totalCents: Money, weights: readonly string[]): Promise<Money[]>;
}

/** Error raised by a backend, translated by the interface (i18n key). */
export class BackendError extends Error {
  constructor(
    readonly code: string,
    readonly messageKey: string,
    readonly details?: string,
  ) {
    super(`${code}: ${messageKey}`);
    this.name = 'BackendError';
  }
}
