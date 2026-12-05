import type { AxisReport } from '@/backend/generated/AxisReport';
import { bps, int, money, text, type XCell, type XPage } from '../document';
import type { Kit } from '../kit';

/** D06 — values of a transverse axis: revenue, result, variance, margin, coverage. */
export function axesPage(r: AxisReport, kit: Kit, key: string, source: string): XPage {
  const header = [
    kit.tr('axes.value'),
    kit.labels.family('REVENUE'),
    kit.tr('axes.result', { version: r.compare }),
    kit.tr('axes.resultVariance', { version: r.reference }),
    kit.tr('axes.margin'),
    kit.tr('export.busComplete'),
    kit.tr('export.busTotal'),
  ];
  if (r.perUnitAccount)
    header.push(kit.tr('axes.perUnit', { account: kit.labels.account(r.perUnitAccount) }));
  return {
    page: 'AXES',
    title: kit.tr('axes.title'),
    sheets: [
      {
        name: r.axisName ?? kit.tr('axes.title'),
        title: kit.headline(r.headline, key),
        subtitle: kit.scope(kit.tr('axes.tableTitle', { axis: r.axisName ?? '' })),
        source,
        header,
        rows: r.rows.map((row) => {
          const cells: XCell[] = [
            text(row.label || kit.tr('axes.unassigned')),
            money(row.compare.revenue),
            money(row.compare.result),
            money(row.variance),
            bps(row.compare.marginBps),
            int(row.complete.length),
            int(row.complete.length + row.chargesOnly.length + row.revenueOnly.length),
          ];
          if (r.perUnitAccount) cells.push(money(row.compare.perUnit));
          return cells;
        }),
        labelCols: 1,
        chart: {
          kind: 'bar',
          categories: r.rows.map((row) => row.label || kit.tr('axes.unassigned')),
          series: [
            { name: header[1] ?? '', values: r.rows.map((row) => row.compare.revenue) },
            { name: header[2] ?? '', values: r.rows.map((row) => row.compare.result) },
          ],
        },
      },
    ],
  };
}
