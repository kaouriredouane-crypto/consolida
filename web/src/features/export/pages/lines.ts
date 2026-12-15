import type { LineReport } from '@/backend/generated/LineReport';
import type { LineRow } from '@/backend/generated/LineRow';
import { money, text, type XPage, type XSheet } from '../document';
import type { Kit } from '../kit';
import { figuresCalc, figuresCells, figuresHeader } from './common';

/** D12 — one account or family: months, then breakdowns by account, entity, BU and axis. */
export function linesPage(r: LineReport, kit: Kit, key: string, source: string): XPage {
  const name = r.line.startsWith('A:') ? kit.labels.account(r.line.slice(2)) : kit.labels.family(r.family);
  const breakdown = (title: string, rows: LineRow[], labelOf: (row: LineRow) => string): XSheet => ({
    name: title,
    title,
    subtitle: kit.scope(name),
    source,
    header: [title, ...figuresHeader(kit, r.reference, r.compare)],
    rows: [
      ...rows.map((row) => [text(labelOf(row)), ...figuresCells(row.figures)]),
      [text(kit.tr('common.total')), ...figuresCells(r.total)],
    ],
    labelCols: 1,
    bold: [rows.length],
    calc: [...figuresCalc(1), { op: 'sum', row: rows.length, of: rows.map((_, i) => i) }],
  });
  const sheets: XSheet[] = [
    {
      name: kit.tr('lines.monthsTitle', { line: name }),
      title: kit.headline(r.headline, key),
      subtitle: kit.scope(kit.tr('lines.monthsSubtitle')),
      source,
      header: [kit.tr('common.month'), kit.labels.version(r.reference), kit.labels.version(r.compare)],
      rows: r.months.map((m) => [text(kit.period(m.period)), money(m.reference), money(m.compare)]),
      labelCols: 1,
    },
  ];
  if (r.byAccount.length > 1)
    sheets.push(breakdown(kit.tr('lines.byAccount'), r.byAccount, (x) => kit.labels.account(x.code)));
  if (r.byEntity.length > 0)
    sheets.push(breakdown(kit.tr('lines.byEntity'), r.byEntity, (x) => kit.labels.entity(x.code)));
  if (r.byBu.length > 0) sheets.push(breakdown(kit.tr('lines.byBu'), r.byBu, (x) => kit.labels.bu(x.code)));
  for (const a of r.byAxis) {
    sheets.push(
      breakdown(
        kit.tr('lines.byAxis', { axis: a.name }),
        a.rows,
        (x) => x.label ?? (x.code || kit.tr('lines.unassigned')),
      ),
    );
  }
  return { page: 'LINES', title: `${kit.tr('lines.title')} — ${name}`, sheets };
}
