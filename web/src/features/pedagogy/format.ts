import { formatBps, formatHours, formatInteger, formatPoints } from '@/lib/format';

/** The pedagogical engines count hours in ten-thousandths (CLAUDE.md C5). */
export const H4 = 10_000;

/** Ten-thousandths of an hour → `1 656 h`. */
export function hours4(value: number): string {
  return formatHours(Math.round(value / 100));
}

/** Ten-thousandths of a session or student → whole number with separators. */
export function count4(value: number): string {
  return formatInteger(Math.round(value / H4));
}

/** Millionths → `53,6 %`. */
export function ppm(value: number): string {
  return formatBps(Math.round(value / 100));
}

/** Difference of two ratios in millionths → `−6,4 pts`. */
export function ppmPoints(value: number): string {
  return formatPoints(Math.round(value / 100));
}

/** Ten-thousandths with one decimal (FTE, students per FTE): `1,8`. */
export function decimal4(value: number, locale: string): string {
  return new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(value / H4);
}
