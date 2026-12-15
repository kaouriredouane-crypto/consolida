import type { TreasuryPlanView } from '@/backend/generated/TreasuryPlanView';
import { money, text, type XCalc, type XCell, type XPage } from '@/features/export/document';
import type { Tr } from '@/features/statements/statements-export';
import { columnLabel } from './format';

/**
 * Cash plan in a workbook: opening cash, receipts and payments by period,
 * net flow and closing cash, as on the screen.
 */
export function treasuryPlanPage(v: TreasuryPlanView, tr: Tr, currency: string): XPage {
  const scope = `${v.version} · ${v.period ?? '—'} · ${v.entity ?? tr('treasuryPlan.toolbar.group')} · ${tr(`treasuryPlan.horizons.${v.horizon}`)} · ${currency}`;
  const blank: XCell[] = v.columns.map(() => text(null));
  const rows: XCell[][] = [
    [text(tr('treasuryPlan.lines.openingCash')), money(v.openingCash), ...blank.slice(1), text(null)],
    ...v.lines.map((l) => [
      text(tr(`treasuryPlan.lines.${l.key}`)),
      ...l.values.map((c) => money(c)),
      money(l.key === 'closingCash' ? (l.values[l.values.length - 1] ?? 0) : l.total),
    ]),
  ];
  const bold = v.lines.flatMap((l, i) => (l.key === 'netFlow' || l.key === 'closingCash' ? [i + 1] : []));
  const closing = v.lines.find((l) => l.key === 'closingCash');
  // Net flow = Σ flows; closing cash = previous closing (or opening) + net
  // flow; the total column sums the periods of a flow line.
  const n = v.columns.length;
  const net = v.lines.findIndex((l) => l.key === 'netFlow') + 1;
  const close = v.lines.findIndex((l) => l.key === 'closingCash') + 1;
  const calc: XCalc[] = [{ op: 'add', col: n + 1, of: v.columns.map((_, i) => i + 1) }];
  if (net > 1) calc.push({ op: 'sum', row: net, of: Array.from({ length: net - 1 }, (_, i) => i + 1) });
  if (net > 0 && close > 0)
    v.columns.forEach((_, i) =>
      calc.push({
        op: 'cell',
        row: close,
        col: i + 1,
        terms: [i === 0 ? [0, 1] : [close, i], [net, i + 1]],
      }),
    );
  return {
    page: 'TREASURY_PLAN',
    title: tr('treasuryPlan.title'),
    sheets: [
      {
        name: tr('treasuryPlan.table.title'),
        title: tr('treasuryPlan.table.title'),
        subtitle: scope,
        source: tr('treasuryPlan.chart.source'),
        header: [
          tr('treasuryPlan.table.heading'),
          ...v.columns.map((c) => columnLabel(c)),
          tr('treasuryPlan.table.total'),
        ],
        rows,
        labelCols: 1,
        bold: [0, ...bold],
        calc,
        ...(closing
          ? {
              chart: {
                kind: 'bar' as const,
                categories: v.columns.map((c) => columnLabel(c)),
                series: [{ name: tr('treasuryPlan.lines.closingCash'), values: closing.values }],
              },
            }
          : {}),
      },
    ],
  };
}
