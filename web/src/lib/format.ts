/**
 * Display formatting of numbers (DESIGN §4). Presentation only: no business
 * computation happens here. Amounts arrive as integer cents; every rounding
 * below is done on integers (no floating point on money, rule C5).
 */

/** Narrow no-break space (U+202F), the Moroccan/French thousands separator. */
export const THIN_SPACE = ' ';
const NBSP = ' ';
const MINUS = '−';

export type Unit = 'MAD' | 'kMAD' | 'MMAD';

function groupThousands(digits: string): string {
  return digits.replace(/\B(?=(\d{3})+(?!\d))/g, THIN_SPACE);
}

/** Integer division of a non-negative integer, rounded half up. */
function divRound(value: number, divisor: number): number {
  const quotient = Math.trunc(value / divisor);
  const remainder = value - quotient * divisor;
  return remainder * 2 >= divisor ? quotient + 1 : quotient;
}

/** `scaled` holds `decimals` implied decimals: 307 with 1 → "30,7". */
function fixed(scaled: number, decimals: number): string {
  const digits = String(scaled).padStart(decimals + 1, '0');
  if (decimals === 0) return groupThousands(digits);
  return `${groupThousands(digits.slice(0, -decimals))},${digits.slice(-decimals)}`;
}

function wrapNegative(body: string, negative: boolean): string {
  return negative ? `(${body})` : body;
}

/** `1 234 567,89`; negatives in parentheses `(1 250,00)`. */
export function formatCents(cents: number, options: { decimals?: boolean } = {}): string {
  if (!Number.isSafeInteger(cents)) return 'n.d.';
  const { decimals = true } = options;
  const abs = Math.abs(cents);
  const body = decimals ? fixed(abs, 2) : fixed(divRound(abs, 100), 0);
  return wrapNegative(body, cents < 0);
}

/** Amount in a table unit, without the unit (shown in the header). */
export function formatAmount(cents: number, unit: Unit): string {
  if (!Number.isSafeInteger(cents)) return 'n.d.';
  const abs = Math.abs(cents);
  const body =
    unit === 'MMAD'
      ? fixed(divRound(abs, 10_000_000), 1)
      : unit === 'kMAD'
        ? fixed(divRound(abs, 100_000), 0)
        : fixed(divRound(abs, 100), 0);
  return wrapNegative(body, cents < 0);
}

/** Compact amount with its unit: `30,7 M MAD`, `412 k MAD`, `950 MAD`. */
export function formatCompact(cents: number, currency = 'MAD'): string {
  if (!Number.isSafeInteger(cents)) return 'n.d.';
  const abs = Math.abs(cents);
  let body: string;
  if (abs >= 100_000_000_000) body = `${fixed(divRound(abs, 10_000_000_000), 1)}${NBSP}Md`;
  else if (abs >= 1_000_000_00) body = `${fixed(divRound(abs, 10_000_000), 1)}${NBSP}M`;
  else if (abs >= 1_000_00) body = `${fixed(divRound(abs, 100_000), 0)}${NBSP}k`;
  else body = fixed(divRound(abs, 100), 0);
  return wrapNegative(`${body}${NBSP}${currency}`, cents < 0);
}

/** Exact whole-currency amount from cents: `5 076 MAD`. */
export function formatMoney(cents: number, currency = 'MAD'): string {
  if (!Number.isSafeInteger(cents)) return 'n.d.';
  return wrapNegative(`${fixed(divRound(Math.abs(cents), 100), 0)}${NBSP}${currency}`, cents < 0);
}

/** Whole-currency amount (KPI values): `40 977 MAD`. */
export function formatUnits(units: number, currency = 'MAD'): string {
  if (!Number.isSafeInteger(units)) return 'n.d.';
  return wrapNegative(`${fixed(Math.abs(units), 0)}${NBSP}${currency}`, units < 0);
}

/** Basis points as a percentage with one decimal: 420 → `4,2 %`. */
export function formatBps(bps: number | null | undefined, options: { signed?: boolean } = {}): string {
  if (bps === null || bps === undefined || !Number.isSafeInteger(bps)) return 'n.d.';
  const body = `${fixed(divRound(Math.abs(bps), 10), 1)}${NBSP}%`;
  if (!options.signed || bps === 0) return bps < 0 ? `${MINUS}${body}` : body;
  return `${bps > 0 ? '+' : MINUS}${body}`;
}

/** Basis points of a multiple with two decimals: 13 333 → `1,33 ×`. */
export function formatTimes(bps: number | null | undefined, options: { signed?: boolean } = {}): string {
  if (bps === null || bps === undefined || !Number.isSafeInteger(bps)) return 'n.d.';
  const hundredths = divRound(Math.abs(bps), 100);
  const body = `${fixed(hundredths, 2)}${NBSP}×`;
  if (hundredths === 0) return body;
  if (!options.signed) return bps < 0 ? `${MINUS}${body}` : body;
  return `${bps > 0 ? '+' : MINUS}${body}`;
}

/** Difference of two rates in points: -640 bps → `−6,4 pts`. */
export function formatPoints(bps: number): string {
  if (!Number.isSafeInteger(bps)) return 'n.d.';
  const tenths = divRound(Math.abs(bps), 10);
  const body = `${fixed(tenths, 1)}${NBSP}pts`;
  // A variance that rounds to zero carries no sign (not « −0,0 pts »).
  return tenths === 0 ? body : `${bps > 0 ? '+' : MINUS}${body}`;
}

/** Tenths as a decimal with one digit: 624 → `62,4`, signed on demand. */
export function formatTenths(tenths: number | null | undefined, options: { signed?: boolean } = {}): string {
  if (tenths === null || tenths === undefined || !Number.isSafeInteger(tenths)) return 'n.d.';
  const body = fixed(Math.abs(tenths), 1);
  if (tenths === 0) return body;
  if (tenths < 0) return `${MINUS}${body}`;
  return options.signed ? `+${body}` : body;
}

/** Signed compact variance: `+2,4 M MAD`, `−826 k MAD`. */
export function formatSignedCompact(cents: number): string {
  if (cents === 0) return formatCompact(0);
  return `${cents > 0 ? '+' : MINUS}${formatCompact(Math.abs(cents))}`;
}

/** Hundredths of an hour → `12 132 h`. */
export function formatHours(centiHours: number): string {
  if (!Number.isSafeInteger(centiHours)) return 'n.d.';
  return `${fixed(divRound(Math.abs(centiHours), 100), 0)}${NBSP}h`;
}

/** Hundredths of a driver unit → `1 500` or `12,25` (decimals only if any). */
export function formatQuantity(hundredths: number): string {
  if (!Number.isSafeInteger(hundredths)) return 'n.d.';
  const abs = Math.abs(hundredths);
  const body = abs % 100 === 0 ? fixed(abs / 100, 0) : fixed(abs, 2);
  return hundredths < 0 ? `${MINUS}${body}` : body;
}

/** Plain integer with thousands separators: `1 400`. */
export function formatInteger(value: number, options: { signed?: boolean } = {}): string {
  if (!Number.isSafeInteger(value)) return 'n.d.';
  const body = fixed(Math.abs(value), 0);
  if (value < 0) return `${MINUS}${body}`;
  return options.signed && value > 0 ? `+${body}` : body;
}

/** Formats a decimal string (e.g. "12.5") with a comma: `12,5`. */
export function formatDecimalString(value: string): string {
  return value.replace('.', ',');
}

/** `2027-03` → localized short month and year (`mars 2027`). */
export function formatPeriod(period: string, locale: string, style: 'short' | 'long' = 'long'): string {
  const [year, month] = period.split('-').map(Number);
  if (!year || !month) return period;
  const date = new Date(Date.UTC(year, month - 1, 1));
  return new Intl.DateTimeFormat(locale, {
    month: style === 'long' ? 'long' : 'short',
    year: style === 'long' ? 'numeric' : '2-digit',
    timeZone: 'UTC',
  }).format(date);
}
