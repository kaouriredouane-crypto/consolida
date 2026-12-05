import type { PnlStatement } from '@/backend/generated/PnlStatement';
import type { StatementRow } from '@/backend/generated/StatementRow';
import { statementRowLabel } from '@/features/dashboard/statement';
import { money, text, type XCell, type XPage } from '../document';
import type { Kit } from '../kit';
import { figuresCells, figuresHeader } from './common';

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
        // Slides: balances and lines; the entity and BU detail stays in Excel.
        deckRows: r.rows.flatMap((row, i) => (row.level <= 1 ? [i] : [])),
      },
    ],
  };
}
