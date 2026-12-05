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
    };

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
