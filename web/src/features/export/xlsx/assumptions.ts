import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XCell } from '../document';
import { type Grid, lines, plain } from './grid';
import { cellRef } from './package';
import { C0, HEADER_ROW } from './sheets';
import type { palette, StyleBook } from './styles';

type Translate = (key: string, values?: Record<string, string>) => string;
type Styles = ReturnType<typeof palette>;

/** An amount of the core read by a formula of a view. */
export interface Input {
  /** Name of the view sheet. */
  sheet: string;
  /** Row of the table (its label columns). */
  label: string;
  /** Column of the table (its header). */
  column: string;
  cell: XCell;
}

/** Column of the amounts in the « Hypothèses » sheet. */
const VALUE = C0 + 3;

const quoted = (sheet: string) => `'${sheet.replace(/'/g, "''")}'`;

/** Absolute reference of input `n` (0-based) of the sheet, without the sheet name. */
function absolute(n: number): string {
  const [, col = 'A', row = '1'] = /^([A-Z]+)(\d+)$/.exec(cellRef(HEADER_ROW + 1 + n, VALUE)) ?? [];
  return `$${col}$${row}`;
}

/** Reference of input `n` (0-based), from a view sheet. */
export const inputRef = (sheet: string, n: number) => `${quoted(sheet)}!${absolute(n)}`;

/** Range of the amounts, for the workbook's defined name. */
export const inputsRange = (sheet: string, count: number) =>
  `${quoted(sheet)}!${absolute(0)}:${absolute(Math.max(0, count - 1))}`;

/**
 * The « Hypothèses » sheet: every amount of the core that a formula of a
 * view reads, one per row, in blue on a light fill. Changing one
 * recomputes the variances, rates, totals and balances that use it.
 */
export function assumptionsSheet(
  g: Grid,
  inputs: Input[],
  st: Styles,
  book: StyleBook,
  ctx: ExportContext,
  tr: Translate,
  cover: string,
) {
  const w = [30, 46, 26, 18];
  const last = C0 + w.length - 1;
  const band = (r: number, text: string, style: number, height: number) => {
    g.set(r, C0, text, style);
    g.band(r, C0, last, style);
    g.merge(r, C0, last);
    g.height(r, height);
  };
  g.set(0, C0, `${ctx.holdingName} · ${tr('export.assumptions.sheet')}`.toUpperCase(), book.id(st.brand));
  g.merge(0, C0, last - 1);
  g.set(0, last, `← ${tr('export.deliverable.back')}`, book.id(st.link));
  g.link(0, last, cover);
  g.height(0, 20);
  const title = tr('export.assumptions.title');
  band(1, title, book.id(st.title), 22 * lines(title, 120, 1.75) + 6);
  const note = tr('export.assumptions.note');
  band(2, note, book.id(st.subtitle), 14 * lines(note, 120, 1.05) + 2);
  band(3, tr('export.unitNote', { unit: ctx.currency }), book.id(st.noteRight), 14);
  g.height(4, 4);
  const head = ['view', 'line', 'column', 'amount'];
  head.forEach((k, i) => g.set(HEADER_ROW, C0 + i, tr(`export.assumptions.${k}`), book.id(st.head(i === 3))));
  g.height(HEADER_ROW, 24);
  inputs.forEach((input, n) => {
    const r = HEADER_ROW + 1 + n;
    const end = n === inputs.length - 1;
    const base = st.cell({ bold: false, last: end, label: true, right: false });
    g.set(r, C0, input.sheet, book.id({ ...base, ...(st.tocLink.font ? { font: st.tocLink.font } : {}) }));
    g.link(r, C0, input.sheet);
    g.set(r, C0 + 1, input.label, book.id(base));
    g.set(r, C0 + 2, input.column, book.id(base));
    const c = plain(input.cell);
    g.set(r, VALUE, c.value, book.id(st.input(c.format, end)), c.format);
    g.height(r, 16);
  });
  const end = HEADER_ROW + Math.max(1, inputs.length);
  g.set(end + 2, C0, tr('export.assumptions.source'), book.id(st.note));
  return { cols: [3, ...w], last, end };
}
