import type { TreasuryUnit } from '@/backend/generated/TreasuryUnit';
import { formatAmount, formatTenths, type Unit } from '@/lib/format';

type T = (key: string, values?: Record<string, string>) => string;

/** Tenths of a day → `62,4 j` (`d` in English). */
export function formatDays(t: T, tenths: number | null, signed = false): string {
  if (tenths === null) return 'n.d.';
  return t('treasury.days', { value: formatTenths(tenths, { signed }) });
}

/** Signed amount: `+1 250`, `−80`. */
function signedAmount(cents: number, unit: Unit): string {
  const sign = cents > 0 ? '+' : cents < 0 ? '−' : '';
  return `${sign}${formatAmount(Math.abs(cents), unit)}`;
}

/** Value of an indicator: days or an amount. */
export function treasuryValue(t: T, kind: TreasuryUnit, v: number | null, unit: Unit): string {
  if (v === null) return 'n.d.';
  return kind === 'DAYS' ? formatDays(t, v) : formatAmount(v, unit);
}

/** Change on the previous month: days or an amount, signed. */
export function treasuryDelta(t: T, kind: TreasuryUnit, v: number, unit: Unit): string {
  return kind === 'DAYS' ? formatDays(t, v, true) : signedAmount(v, unit);
}
