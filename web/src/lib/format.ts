/**
 * Display formatting of amounts (DESIGN §4). Presentation only: no business
 * computation happens here. Amounts arrive as integer cents.
 */

/** Narrow no-break space (U+202F), the Moroccan/French thousands separator. */
export const THIN_SPACE = ' ';

function groupThousands(digits: string): string {
  return digits.replace(/\B(?=(\d{3})+(?!\d))/g, THIN_SPACE);
}

/**
 * Formats cents as `1 234 567,89`; negatives in parentheses `(1 250,00)`.
 * Uses integer string operations only (no floating-point rounding).
 */
export function formatCents(cents: number, options: { decimals?: boolean } = {}): string {
  if (!Number.isSafeInteger(cents)) return 'n.d.';
  const { decimals = true } = options;
  const negative = cents < 0;
  const digits = String(Math.abs(cents)).padStart(3, '0');
  const units = groupThousands(digits.slice(0, -2));
  const fraction = digits.slice(-2);
  const body = decimals ? `${units},${fraction}` : units;
  return negative ? `(${body})` : body;
}

/** Formats a decimal string (e.g. "12.5") with a comma: `12,5`. */
export function formatDecimalString(value: string): string {
  return value.replace('.', ',');
}
