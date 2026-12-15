import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XPage, XSheet } from '../document';
import { Grid, lines, plain } from './grid';
import type { palette, StyleBook } from './styles';

type Translate = (key: string, values?: Record<string, string>) => string;
type Styles = ReturnType<typeof palette>;

/** Row of the table header in a view sheet (0-based): title block above. */
export const HEADER_ROW = 5;
/** First column of the tables: column A is a narrow margin. */
export const C0 = 1;

const day = (iso: string) => iso.slice(0, 10).split('-').reverse().join('/');

/** Character widths of the columns of a view: labels wider, figures even. */
function widths(sheet: XSheet, rows: (string | number | null)[][]): number[] {
  return sheet.header.map((h, ci) =>
    Math.min(
      ci < sheet.labelCols ? 52 : 18,
      Math.max(
        ci < sheet.labelCols ? 18 : 13,
        ...String(h)
          .split(/\s+/)
          .map((w) => w.length + 3),
        ...rows.slice(0, 200).map((r) => {
          const v = r[ci];
          return typeof v === 'number'
            ? Math.abs(v).toFixed(0).length * 1.35 + 4
            : String(v ?? '').length + 3;
        }),
      ),
    ),
  );
}

/** One view: brand line, message title, subtitle, unit, table, source. */
export function viewSheet(
  g: Grid,
  sheet: XSheet,
  page: XPage,
  st: Styles,
  book: StyleBook,
  ctx: ExportContext,
  tr: Translate,
  cover: string,
) {
  const body = sheet.rows.map((r) => r.map(plain));
  const cols = Math.max(1, sheet.header.length);
  const last = C0 + cols - 1;
  const w = widths(
    sheet,
    body.map((r) => r.map((c) => c.value)),
  );
  // Narrow tables: the title block runs over spare columns so that the
  // message title keeps a readable line length.
  while (w.reduce((a, b) => a + b, 0) < 100) w.push(14);
  const span = C0 + w.length - 1;
  const total = w.reduce((a, b) => a + b, 0);

  g.set(0, C0, `${ctx.holdingName} · ${page.title}`.toUpperCase(), book.id(st.brand));
  g.merge(0, C0, span - 1);
  g.set(0, span, `← ${tr('export.deliverable.back')}`, book.id(st.link));
  g.link(0, span, cover);
  g.height(0, 20);
  g.set(1, C0, sheet.title, book.id(st.title));
  g.band(1, C0, span, book.id(st.title));
  g.merge(1, C0, span);
  g.height(1, 22 * lines(sheet.title, total, 1.75) + 6);
  g.set(2, C0, sheet.subtitle, book.id(st.subtitle));
  g.band(2, C0, span, book.id(st.subtitle));
  g.merge(2, C0, span);
  g.height(2, 14 * lines(sheet.subtitle, total, 1.05) + 2);
  g.set(3, C0, tr('export.unitNote', { unit: ctx.currency }), book.id(st.noteRight));
  g.band(3, C0, last, book.id(st.noteRight));
  g.merge(3, C0, last);
  g.height(4, 4);

  sheet.header.forEach((h, ci) => g.set(HEADER_ROW, C0 + ci, h, book.id(st.head(ci >= sheet.labelCols))));
  g.height(HEADER_ROW, 30);
  body.forEach((row, ri) => {
    const bold = sheet.bold?.includes(ri) ?? false;
    const isLast = ri === body.length - 1;
    for (let ci = 0; ci < cols; ci++) {
      const c = row[ci] ?? { value: null };
      const label = ci < sheet.labelCols;
      const style = st.cell({
        ...(c.format ? { format: c.format } : {}),
        bold,
        last: isLast,
        label,
        right: !label && typeof c.value === 'number',
      });
      g.set(HEADER_ROW + 1 + ri, C0 + ci, c.value ?? '', book.id(style), c.format);
    }
    g.height(HEADER_ROW + 1 + ri, 18);
  });
  const end = HEADER_ROW + body.length;
  g.set(end + 2, C0, sheet.source, book.id(st.note));
  return { cols: [3, ...w], last, end };
}

/** Cover sheet: holding, report title, details and linked contents. */
export function coverSheet(
  g: Grid,
  pages: XPage[],
  names: string[][],
  st: Styles,
  book: StyleBook,
  ctx: ExportContext,
  tr: Translate,
  /** The « Hypothèses » sheet, listed last, when the workbook has formulas. */
  assumptions?: string,
) {
  const L = 4;
  g.set(1, C0, ctx.holdingName.toUpperCase(), book.id(st.brand));
  const title = pages.map((p) => p.title).join(' · ');
  g.set(2, C0, title, book.id(st.coverTitle));
  g.band(2, C0, L, book.id(st.coverTitle));
  g.merge(2, C0, L);
  g.height(2, 34 * lines(title, 110, 2.4) + 8);
  g.set(3, C0, tr('export.deliverable.generated', { date: day(ctx.generatedAt) }), book.id(st.subtitle));
  g.merge(3, C0, L);
  g.band(4, C0, L, book.id(st.rule));
  g.height(4, 8);
  const meta: [string, string][] = [
    [tr('export.cover.author'), ctx.author],
    [tr('export.cover.date'), ctx.generatedAt.slice(0, 16).replace('T', ' ')],
    [tr('export.cover.currency'), ctx.currency],
    [tr('export.cover.masked'), tr(ctx.maskNames ? 'export.cover.yes' : 'export.cover.no')],
  ];
  meta.forEach(([k, v], i) => {
    g.set(6 + i, C0, k, book.id(st.metaLabel));
    g.set(6 + i, C0 + 2, v, book.id(st.metaValue));
  });
  const top = 12;
  g.set(top, C0, tr('export.cover.contents').toUpperCase(), book.id(st.section));
  g.band(top, C0, L, book.id(st.section));
  g.height(top, 20);
  const head = [
    'export.deliverable.number',
    'export.deliverable.page',
    'export.deliverable.sheet',
    'export.deliverable.message',
  ];
  head.forEach((k, i) => g.set(top + 1, C0 + i, tr(k), book.id(st.head(false))));
  g.height(top + 1, 22);
  const rows = pages.flatMap((p, pi) =>
    p.sheets.map((s, si) => ({ page: p.title, name: names[pi]?.[si] ?? s.name, title: s.title })),
  );
  if (assumptions)
    rows.push({ page: assumptions, name: assumptions, title: tr('export.assumptions.message') });
  let r = top + 2;
  let n = 1;
  rows.forEach((s) => {
    const name = s.name;
    const last = n === rows.length;
    const base = (right = false) => st.cell({ bold: false, last, label: !right, right });
    g.set(r, C0, n, book.id(base(true)));
    g.set(r, C0 + 1, s.page, book.id(base()));
    g.set(r, C0 + 2, name, book.id({ ...base(), ...(st.tocLink.font ? { font: st.tocLink.font } : {}) }));
    g.link(r, C0 + 2, name);
    g.set(r, C0 + 3, s.title, book.id({ ...base(), wrap: true }));
    g.height(r, 16 * lines(s.title, 70, 1.05) + 6);
    r++;
    n++;
  });
  g.set(
    r + 1,
    C0,
    `${tr('export.deliverable.confidential')} · ${tr(assumptions ? 'export.deliverable.formulas' : 'export.deliverable.frozen')}`.toUpperCase(),
    book.id(st.confidential),
  );
  return { cols: [3, 6, 30, 40, 70] };
}
