import { neutralise, type XCell } from '../document';
import { cellRef, xmlSafe } from './package';
import { FORMATS, type FormatName } from './styles';

export type Value = string | number | null;

/** Value of an exported cell: cents → currency units, basis points → ratio. */
export function plain(cell: XCell): { value: Value; format?: FormatName } {
  switch (cell.k) {
    case 'text':
      return { value: neutralise(cell.v) };
    case 'money':
      return { value: cell.v / 100, format: 'money' };
    case 'bps':
      return { value: cell.v / 10_000, format: 'bps' };
    case 'qty':
      return { value: cell.v / 100, format: cell.v % 100 === 0 ? 'qtyWhole' : 'qty' };
    case 'int':
      return { value: cell.v, format: 'int' };
    default:
      return { value: null };
  }
}

/** Longest text an Excel cell holds. */
const MAX_TEXT = 32_767;

/**
 * Text safe for a cell: neutralised (CLAUDE.md §7), without the control
 * characters that XML 1.0 forbids (imported labels can carry them), without
 * unpaired surrogates, and cut to the length Excel accepts.
 */
export function cellText(value: string): string {
  const clean = xmlSafe(neutralise(value));
  return clean.length > MAX_TEXT ? `${clean.slice(0, MAX_TEXT - 1)}…` : clean;
}

/** A number Excel can store, or an empty cell. */
const finite = (v: Value): Value => (typeof v === 'number' && !Number.isFinite(v) ? null : v);

/**
 * Cells of one sheet before SheetJS writes them: values, style indexes,
 * merges, internal links and row heights. Text is neutralised on entry
 * (CLAUDE.md §7).
 */
export class Grid {
  readonly values: Value[][] = [];
  readonly styles = new Map<string, number>();
  readonly formats = new Map<string, string>();
  readonly merges: { s: { r: number; c: number }; e: { r: number; c: number } }[] = [];
  readonly links = new Map<string, string>();
  readonly heights: number[] = [];
  /** Formula per cell reference (without `=`); the cell keeps its value as the cached result. */
  readonly formulas = new Map<string, string>();

  set(r: number, c: number, value: Value, style: number, format?: FormatName): void {
    const row = (this.values[r] ??= []);
    while (row.length < c) row.push(null);
    row[c] = typeof value === 'string' ? cellText(value) : finite(value);
    if (style) this.styles.set(cellRef(r, c), style);
    if (format) this.formats.set(cellRef(r, c), FORMATS[format]);
  }

  /** Styles a run of cells (an empty string keeps the cell in the file). */
  band(r: number, from: number, to: number, style: number): void {
    for (let c = from; c <= to; c++) {
      const v = this.values[r]?.[c];
      this.set(r, c, v ?? '', style);
    }
  }

  merge(r: number, from: number, to: number): void {
    if (to > from) this.merges.push({ s: { r, c: from }, e: { r, c: to } });
  }

  /** Link to a cell of another sheet of the workbook. */
  link(r: number, c: number, sheet: string): void {
    this.links.set(cellRef(r, c), `#'${sheet.replace(/'/g, "''")}'!A1`);
  }

  formula(r: number, c: number, f: string): void {
    this.formulas.set(cellRef(r, c), f);
  }

  height(r: number, points: number): void {
    // Excel refuses a row taller than 409 points.
    this.heights[r] = Math.min(409, Math.max(0, points));
  }

  /** Rows of the sheet, padded so that every row exists. */
  rows(): Value[][] {
    return Array.from({ length: this.values.length }, (_, r) => this.values[r] ?? []);
  }
}

/** Lines a wrapped text takes in a merged run of `width` characters. */
export function lines(text: string, width: number, charWidth: number): number {
  const per = Math.max(10, Math.floor(width / charWidth));
  return Math.max(1, Math.ceil(text.length / per));
}
