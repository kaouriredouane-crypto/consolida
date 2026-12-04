/**
 * Parsing of figures typed in forms into the integer units of the core
 * (cents, basis points). String-only arithmetic: no floating point, so
 * "0,1" is exactly 10 cents. The core validates the result again.
 */

/** Splits `"1 234,5"` into sign, integer and fraction digits. */
function split(text: string): { negative: boolean; int: string; frac: string } | null {
  const cleaned = text.replace(/[\s\u00a0\u202f]/g, '');
  const match = /^(-?)(\d*)(?:[.,](\d*))?$/.exec(cleaned);
  if (!match || (!match[2] && !match[3])) return null;
  return { negative: match[1] === '-', int: match[2] ?? '', frac: match[3] ?? '' };
}

function toScaled(text: string, scale: number, allowNegative: boolean): number | null {
  const parts = split(text);
  if (!parts || (parts.negative && !allowNegative) || parts.frac.length > scale) return null;
  const digits = `${parts.int || '0'}${parts.frac.padEnd(scale, '0')}`.replace(/^0+(?=\d)/, '');
  const value = Number(digits);
  if (!Number.isSafeInteger(value)) return null;
  return parts.negative && value !== 0 ? -value : value;
}

/** `"50 000"` → 5 000 000 cents; at most 2 decimals; `null` if invalid. */
export function parseMoney(text: string): number | null {
  return toScaled(text, 2, false);
}

/** `"5"` → 500 bps, `"2,5"` → 250; at most 2 decimals; `null` if invalid. */
export function parsePercent(text: string): number | null {
  return toScaled(text, 2, false);
}

/** Integer units shown back as editable text (`500` bps → `"5"`). */
export function scaledToText(value: number, scale = 2): string {
  const negative = value < 0;
  const digits = String(Math.abs(value)).padStart(scale + 1, '0');
  const int = digits.slice(0, digits.length - scale);
  const frac = digits.slice(digits.length - scale).replace(/0+$/, '');
  return `${negative ? '-' : ''}${int}${frac ? `,${frac}` : ''}`;
}

/** Text → integer with `scale` decimals (`"1,5"`, 4 → 15 000); `null` if invalid. */
export function parseScaled(text: string, scale: number, allowNegative = false): number | null {
  return toScaled(text, scale, allowNegative);
}
