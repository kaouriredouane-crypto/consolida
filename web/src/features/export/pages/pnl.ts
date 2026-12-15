import type { PnlStatement } from '@/backend/generated/PnlStatement';
import type { StatementRow } from '@/backend/generated/StatementRow';
import { statementRowLabel } from '@/features/dashboard/statement';
import { money, text, type XCell, type XPage } from '../document';
import type { Kit } from '../kit';
import { figuresCalc, figuresCells, figuresHeader } from './common';
import type { XCalc } from '../document';

/** D02 — income statement by intermediate balances, every level unfolded. */
export function pnlPage(r: PnlStatement, kit: Kit, key: string, source: string): XPage {
  const label = (row: StatementRow) =>
    `${'  '.repeat(row.level)}${statementRowLabel(row, kit.tr, kit.labels)}`;
  const header = [kit.tr('export.line'), ...figuresHeader(kit, r.reference, r.compare)];
  if (r.prior) header.push(kit.tr('pnl.priorColumn', { version: r.prior }));
  if (r.hasLanding) header.push(kit.tr('common.landing'));
  const rows = r.rows.map((row): XCell[] => {
    const cells: XCell[] = [text(label(row)), ...figuresCells(row.figures)];
    if (r.prior) cells.push(money(row.figures.prior));
    if (r.hasLanding) cells.push(money(row.figures.landing));
    return cells;
  });
  // A balance sums its member lines, a line its entities, an entity its BUs.
  const index = new Map(r.rows.map((row, i) => [row.id, i]));
  const sums = r.rows.flatMap((row, i): XCalc[] => {
    const of =
      row.members.length > 0
        ? row.members.flatMap((id) => (index.has(id) ? [index.get(id) ?? 0] : []))
        : r.rows.flatMap((x, j) => (x.parentId === row.id ? [j] : []));
    return of.length > 0 ? [{ op: 'sum', row: i, of }] : [];
  });
  return {
    page: 'PNL',
    title: kit.tr('pnl.title'),
    sheets: [
      {
        name: kit.tr('pnl.title'),
        title: kit.headline(r.headline, key),
        subtitle: kit.scope(kit.tr('pnl.measure')),
        source,
        header,
        rows,
        labelCols: 1,
        bold: r.rows.flatMap((row, i) => (row.level === 0 ? [i] : [])),
        calc: [...figuresCalc(1), ...sums],
        // Slides: balances and lines; the entity and BU detail stays in Excel.
        deckRows: r.rows.flatMap((row, i) => (row.level <= 1 ? [i] : [])),
      },
    ],
  };
}
