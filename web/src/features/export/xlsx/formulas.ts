import type { XCalc, XCell, XSheet } from '../document';

/**
 * Formulas of one view sheet, from the {@link XCalc} of its builder. A
 * formula is kept only where it gives exactly the value the core returned
 * (compared in cents and basis points, before any rounding to currency
 * units): Excel shows the figures of the screen, and recomputes them when
 * an amount of the « Hypothèses » sheet changes.
 */
export interface SheetFormulas {
  /** Body cell `ri:ci` → formula without `=`, cells as A1 references. */
  formulas: Map<string, string>;
  /** Body cells read by a formula and holding an amount from the core. */
  inputs: string[];
  /** Columns coloured by sign (favourable ≥ 0). */
  toned: number[];
}

export const key = (ri: number, ci: number) => `${ri}:${ci}`;

/** Number of a cell in its unit of storage (cents, basis points…), or null. */
const raw = (c: XCell | undefined): number | null => (c && c.k !== 'text' && c.k !== 'empty' ? c.v : null);

/** Rounded half away from zero, as the core and Excel's ROUND do. */
const round = (x: number) => Math.sign(x) * Math.round(Math.abs(x));

/** Arguments of SUM: runs of consecutive rows become ranges. */
function sumArgs(rows: number[], ref: (ri: number) => string): string[] {
  const sorted = [...new Set(rows)].sort((a, b) => a - b);
  const out: string[] = [];
  for (let i = 0; i < sorted.length;) {
    let j = i;
    while (j + 1 < sorted.length && sorted[j + 1] === (sorted[j] ?? 0) + 1) j++;
    const a = sorted[i] ?? 0;
    const b = sorted[j] ?? 0;
    out.push(a === b ? ref(a) : `${ref(a)}:${ref(b)}`);
    i = j + 1;
  }
  return out;
}

/** Decimals of a cell in the unit Excel shows (currency units, ratio…). */
const DECIMALS: Partial<Record<XCell['k'], number>> = { money: 2, bps: 4, qty: 2, int: 0 };

/**
 * A sum of amounts in binary floating point leaves residues (−1E-8 shows
 * as « (0) »): the result is rounded to the cent, which is exact since the
 * core's amounts are whole cents.
 */
const rounded = (f: string, out: XCell | undefined) => `ROUND(${f},${DECIMALS[out?.k ?? 'money'] ?? 2})`;

/** Excel takes 255 arguments and 8 192 characters per formula. */
const fits = (args: string[]) => args.length <= 255 && args.join(',').length < 8_000;

export function sheetFormulas(sheet: XSheet, ref: (ri: number, ci: number) => string): SheetFormulas {
  const formulas = new Map<string, string>();
  const operands = new Set<string>();
  const toned = new Set<number>();
  const calc: XCalc[] = sheet.calc ?? [];
  const cell = (ri: number, ci: number) => sheet.rows[ri]?.[ci];
  const derived = new Set<number>();
  for (const c of calc) if (c.op !== 'sum' && c.op !== 'cell') derived.add(c.col);

  // Row by row: variances, rates and sums of columns.
  for (const c of calc) {
    if (c.op === 'sum' || c.op === 'cell') continue;
    if ((c.op === 'diff' || c.op === 'pct') && c.tone) toned.add(c.col);
    sheet.rows.forEach((_, ri) => {
      const out = raw(cell(ri, c.col));
      if (c.op === 'diff') {
        const a = raw(cell(ri, c.a));
        const b = raw(cell(ri, c.b));
        if (a === null || b === null || out === null || out !== b - a) return;
        formulas.set(key(ri, c.col), rounded(`${ref(ri, c.b)}-${ref(ri, c.a)}`, cell(ri, c.col)));
        operands.add(key(ri, c.a)).add(key(ri, c.b));
      } else if (c.op === 'pct') {
        const num = raw(cell(ri, c.num));
        const den = raw(cell(ri, c.den));
        if (num === null || den === null) return;
        if (den === 0) {
          if (out !== null) return;
        } else {
          const exact = (num * 10_000) / Math.abs(den);
          // A rate that falls exactly between two rounded values may round
          // differently in binary: the core's value is kept.
          if (Math.abs(Math.abs(exact % 1) - 0.5) < 1e-6) return;
          if (out === null || out !== round(exact)) return;
        }
        const n = ref(ri, c.num);
        const d = ref(ri, c.den);
        formulas.set(key(ri, c.col), `IF(${d}=0,"",ROUND(${n}/ABS(${d}),4))`);
        operands.add(key(ri, c.num)).add(key(ri, c.den));
      } else {
        const parts = c.of.map((ci) => raw(cell(ri, ci)));
        if (out === null || parts.some((p) => p === null)) return;
        if (parts.reduce<number>((s, p) => s + (p ?? 0), 0) !== out) return;
        formulas.set(key(ri, c.col), rounded(c.of.map((ci) => ref(ri, ci)).join('+'), cell(ri, c.col)));
        for (const ci of c.of) operands.add(key(ri, ci));
      }
    });
  }

  // Totals and balances: a row is the sum of other rows.
  for (const c of calc) {
    if (c.op !== 'sum' || c.of.length === 0) continue;
    const width = sheet.header.length;
    for (let ci = sheet.labelCols; ci < width; ci++) {
      if (derived.has(ci) || (c.cols && !c.cols.includes(ci))) continue;
      const out = raw(cell(c.row, ci));
      if (out === null) continue;
      const kids = c.of.map((ri) => cell(ri, ci));
      if (kids.some((k) => k?.k === 'text')) continue;
      if (kids.reduce<number>((s, k) => s + (raw(k) ?? 0), 0) !== out) continue;
      const args = sumArgs(c.of, (ri) => ref(ri, ci));
      if (!fits(args)) continue;
      formulas.set(key(c.row, ci), rounded(`SUM(${args.join(',')})`, cell(c.row, ci)));
      for (const ri of c.of) if (raw(cell(ri, ci)) !== null) operands.add(key(ri, ci));
    }
  }

  // Single cells: running balances.
  for (const c of calc) {
    if (c.op !== 'cell' || c.terms.length === 0) continue;
    const out = raw(cell(c.row, c.col));
    const parts = c.terms.map(([ri, ci]) => raw(cell(ri, ci)));
    if (out === null || parts.some((p) => p === null)) continue;
    if (parts.reduce<number>((s, p) => s + (p ?? 0), 0) !== out) continue;
    formulas.set(
      key(c.row, c.col),
      rounded(c.terms.map(([ri, ci]) => ref(ri, ci)).join('+'), cell(c.row, c.col)),
    );
    for (const [ri, ci] of c.terms) operands.add(key(ri, ci));
  }

  const inputs = [...operands].filter((k) => !formulas.has(k));
  const order = (k: string) => k.split(':').map(Number) as [number, number];
  inputs.sort((x, y) => {
    const [a, b] = order(x);
    const [c, d] = order(y);
    return a - c || b - d;
  });
  return { formulas, inputs, toned: [...toned] };
}
