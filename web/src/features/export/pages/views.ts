import type { Dim } from '@/backend/generated/Dim';
import type { ViewColumn } from '@/backend/generated/ViewColumn';
import type { ViewResult } from '@/backend/generated/ViewResult';
import { bps, money, text, type XCell, type XPage } from '../document';
import type { Kit } from '../kit';

/** Labels of the view builder (same as the table on the screen). */
export interface ViewFormat {
  dimTitle: (d: Dim) => string;
  dimValue: (d: Dim, key: string) => string;
  columnLabel: (c: ViewColumn, names: { reference: string; compare: string }) => string;
}

/** D11 — a view of the view builder: its table, total last. */
export function viewsPage(
  r: ViewResult,
  kit: Kit,
  fmt: ViewFormat,
  name: string | null,
  source: string,
): XPage {
  const names = { reference: kit.labels.version(r.reference), compare: kit.labels.version(r.compare) };
  const cell = (i: number, v: number | null): XCell =>
    r.columns[i]?.measure === 'VARIANCE_PCT' ? bps(v) : money(v);
  const dims = r.spec.rows;
  const title = name ?? kit.tr('views.title');
  return {
    page: 'VIEWS',
    title,
    sheets: [
      {
        name: title,
        title,
        subtitle: kit.scope(dims.map(fmt.dimTitle).join(' · ')),
        source,
        header: [...dims.map(fmt.dimTitle), ...r.columns.map((c) => fmt.columnLabel(c, names))],
        rows: [
          ...r.rows.map((row) => [
            ...row.key.map((k, i) => text(dims[i] ? fmt.dimValue(dims[i], k) : k)),
            ...row.values.map((v, i) => cell(i, v)),
          ]),
          [
            text(kit.tr('common.total')),
            ...dims.slice(1).map((): XCell => ({ k: 'empty' })),
            ...r.total.map((v, i) => cell(i, v)),
          ],
        ],
        labelCols: dims.length,
        bold: [r.rows.length],
        calc: [
          {
            op: 'sum',
            row: r.rows.length,
            of: r.rows.map((_, i) => i),
            // Rates are not summed.
            cols: r.columns.flatMap((c, i) => (c.measure === 'VARIANCE_PCT' ? [] : [dims.length + i])),
          },
        ],
      },
    ],
  };
}
