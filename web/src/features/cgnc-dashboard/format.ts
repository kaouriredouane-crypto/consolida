import type { CgncIndicator } from '@/backend/generated/CgncIndicator';
import { formatAmount, formatBps, formatPoints, formatTimes, type Unit } from '@/lib/format';

/** Value of an indicator: an amount, a percentage or a multiple. */
export function indicatorValue(kind: CgncIndicator['kind'], v: number | null, unit: Unit): string {
  if (v === null) return 'n.d.';
  if (kind === 'AMOUNT') return formatAmount(v, unit);
  return kind === 'PERCENT' ? formatBps(v) : formatTimes(v);
}

/** Signed amount: `+1 250`, `−80`. */
export function signedAmount(cents: number, unit: Unit): string {
  const sign = cents > 0 ? '+' : cents < 0 ? '−' : '';
  return `${sign}${formatAmount(Math.abs(cents), unit)}`;
}

/** N − N-1 of an indicator: amount, points of a rate, or a multiple. */
export function indicatorDelta(i: CgncIndicator, unit: Unit): string {
  if (i.delta === null) return '—';
  if (i.kind === 'AMOUNT') return signedAmount(i.delta, unit);
  return i.kind === 'PERCENT' ? formatPoints(i.delta) : formatTimes(i.delta, { signed: true });
}
