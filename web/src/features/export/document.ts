import type { ExportPage } from '@/backend/generated/ExportPage';

/**
 * Cell of an exported table. Amounts stay in integer cents and ratios in
 * basis points until the writer formats them (CLAUDE.md C5): an export
 * shows the figures of the screen, it computes nothing (C6).
 */
export type XCell =
  | { k: 'text'; v: string }
  | { k: 'money'; v: number }
  | { k: 'bps'; v: number }
  | { k: 'int'; v: number }
  /** Quantity in hundredths (students, beds…). */
  | { k: 'qty'; v: number }
  | { k: 'empty' };

/**
 * Native chart of a view (EX-E02). Amounts in cents, as the core returns
 * them; the writer scales them to the unit shown on the slide.
 */
export type XChart =
  | { kind: 'cascade'; labels: string[]; steps: { kind: 'START' | 'DELTA' | 'END'; amount: number }[] }
  | {
      kind: 'bar' | 'line';
      categories: string[];
      series: { name: string; values: (number | null)[] }[];
    }
  /** Flow diagram (« où va chaque dirham »): amounts in cents, labels by node id. */
  | {
      kind: 'flow';
      links: { source: string; target: string; amount: number }[];
      labels: Record<string, string>;
    };

/**
 * How Excel recomputes a cell from others (EX-E03; formulas decided by the
 * owner on 15/12/2026). The core still computes every figure (C6): the
 * writer keeps the core's value as the cached result and writes a formula
 * only where it gives exactly that value.
 */
export type XCalc =
  /** In every row: column `col` = column `b` − column `a`. */
  | { op: 'diff'; col: number; a: number; b: number; tone?: boolean }
  /** In every row: `col` = `num` / |`den`|, to 0.01 % (empty when `den` is 0). */
  | { op: 'pct'; col: number; num: number; den: number; tone?: boolean }
  /** In every row: `col` = Σ columns `of`. */
  | { op: 'add'; col: number; of: number[] }
  /**
   * Row `row` = Σ rows `of`, in the figure columns not derived row by row
   * (only columns `cols` when given).
   */
  | { op: 'sum'; row: number; of: number[]; cols?: number[] }
  /** One cell = Σ other cells (`[row, column]`), such as a running balance. */
  | { op: 'cell'; row: number; col: number; terms: [number, number][] };

/** One view of a page: one sheet of the workbook, one slide, one PDF page. */
export interface XSheet {
  /** Sheet name (shortened to 31 characters by the writer). */
  name: string;
  /** Message title (DESIGN §6.1), as shown on the screen. */
  title: string;
  /** Measure, unit, period and scope (DESIGN §6.2). */
  subtitle: string;
  /** Source line (DESIGN §6.3). */
  source: string;
  header: string[];
  rows: XCell[][];
  /** Leading label columns (frozen with the header). */
  labelCols: number;
  /** Rows kept on slides and PDF pages (all when absent; Excel keeps every row). */
  deckRows?: number[];
  /** Relative column widths, when the default split does not suit. */
  widths?: number[];
  /** Rows in bold (balances, totals). */
  bold?: number[];
  /** Chart shown on the slide and in the PDF, above or instead of the table. */
  chart?: XChart;
  /** Second view of the previous figure (same number, « (suite) »), as a toggle on the screen. */
  continues?: boolean;
  /**
   * Formulas of the Excel sheet. `tone` colours a variance column (green
   * when ≥ 0, red below), the core's own rule for a favourable variance.
   */
  calc?: XCalc[];
}

export interface XPage {
  page: ExportPage;
  /** Page name (breadcrumb). */
  title: string;
  sheets: XSheet[];
}

export const text = (v: string | null | undefined): XCell => (v ? { k: 'text', v } : { k: 'empty' });
export const money = (v: number | null | undefined): XCell =>
  v === null || v === undefined ? { k: 'empty' } : { k: 'money', v };
export const bps = (v: number | null | undefined): XCell =>
  v === null || v === undefined ? { k: 'empty' } : { k: 'bps', v };
export const qty = (v: number | null | undefined): XCell =>
  v === null || v === undefined ? { k: 'empty' } : { k: 'qty', v };
export const int = (v: number | null | undefined): XCell =>
  v === null || v === undefined ? { k: 'empty' } : { k: 'int', v };

/**
 * Text that a spreadsheet would read as a formula (`=`, `+`, `-`, `@`,
 * tab, carriage return) is prefixed with an apostrophe (CLAUDE.md §7).
 */
export function neutralise(value: string): string {
  return /^[=+\-@\t\r]/.test(value) ? `'${value}` : value;
}
