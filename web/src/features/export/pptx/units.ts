import { formatAmount, formatBps, formatInteger, formatQuantity, type Unit } from '@/lib/format';
import type { XCell } from '../document';

/**
 * Unit of a slide, chosen from the largest amount so that figures stay
 * short (DESIGN §6.9: the unit goes in the header, not in the cells).
 */
export function unitFor(amounts: number[]): Unit {
  const max = amounts.reduce((m, v) => Math.max(m, Math.abs(v)), 0);
  if (max >= 1_000_000_000) return 'MMAD';
  if (max >= 10_000_000) return 'kMAD';
  return 'MAD';
}

/** Unit of a table: thousands as on the screen, millions for very large figures. */
export function tableUnitFor(amounts: number[]): Unit {
  const max = amounts.reduce((m, v) => Math.max(m, Math.abs(v)), 0);
  if (max >= 1_000_000_000_000) return 'MMAD';
  if (max >= 10_000_000) return 'kMAD';
  return 'MAD';
}

export function moneyAmounts(rows: XCell[][]): number[] {
  return rows.flatMap((r) => r.flatMap((c) => (c.k === 'money' ? [c.v] : [])));
}

/**
 * Value plotted on a native chart, in the slide unit. Charts need plain
 * numbers; the scaling is display only (the cents stay in the core).
 */
export function plotted(cents: number | null, unit: Unit): number | null {
  if (cents === null) return null;
  if (unit === 'MMAD') return Math.round(cents / 10_000_000) / 10;
  if (unit === 'kMAD') return Math.round(cents / 100_000);
  return Math.round(cents / 100);
}

/** Cents per unit of a chart. */
const PER_UNIT: Record<Unit, number> = { MAD: 100, kMAD: 100_000, MMAD: 100_000_000 };

/**
 * Value plotted on a cascade, in the slide unit, without rounding: a
 * cascade stacks its bars on the running level, so rounding each part
 * would move the effects and erase the small ones next to large totals.
 * The labels round for display through their number format.
 */
export function scaled(cents: number, unit: Unit): number {
  return Math.round((cents / PER_UNIT[unit]) * 1e6) / 1e6;
}

/** Number format of the data labels and axes, per unit. */
export function labelFormat(unit: Unit): string {
  return unit === 'MMAD' ? '#,##0.0;(#,##0.0);;' : '#,##0;(#,##0);;';
}

/** Text of a table cell, formatted as on the screen. */
export function cellText(cell: XCell, unit: Unit): string {
  switch (cell.k) {
    case 'text':
      return cell.v;
    case 'money':
      return formatAmount(cell.v, unit);
    case 'bps':
      return formatBps(cell.v);
    case 'qty':
      return formatQuantity(cell.v);
    case 'int':
      return formatInteger(cell.v);
    default:
      return '';
  }
}
