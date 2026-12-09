import { formatAmount, type Unit } from '@/lib/format';

const MINUS = '−';

/** Signed amount in the unit of the page, `—` for zero. */
export function money(cents: number, unit: Unit): string {
  return cents === 0 ? '—' : `${cents < 0 ? MINUS : ''}${formatAmount(Math.abs(cents), unit)}`;
}

/** `2025-09-15` → `15/09/2025`. */
export function shortDate(iso: string | null | undefined): string {
  if (!iso) return '—';
  return `${iso.slice(8, 10)}/${iso.slice(5, 7)}/${iso.slice(0, 4)}`;
}
