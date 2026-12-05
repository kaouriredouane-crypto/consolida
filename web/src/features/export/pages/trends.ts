import type { TrendReport } from '@/backend/generated/TrendReport';
import { money, text, type XCell, type XPage, type XSheet } from '../document';
import type { Kit } from '../kit';

/** D05 — one sheet per indicator (months, projection, band), then the landings. */
export function trendsPage(r: TrendReport, kit: Kit, key: string, source: string): XPage {
  const headline = kit.headline(r.headline, key);
  const series = r.series.map((s, i): XSheet => {
    const name = kit.tr(`kpis.${s.code}`);
    const header = [kit.tr('trends.month'), r.reference, r.compare];
    if (r.prior) header.push(r.prior);
    header.push(kit.tr('trends.projection'), kit.tr('export.low'), kit.tr('export.high'));
    return {
      name,
      title: i === 0 ? headline : kit.tr('trends.chartTitle', { indicator: name }),
      subtitle: kit.scope(name),
      source,
      header,
      rows: s.points.map((p) => {
        const cells: XCell[] = [text(kit.period(p.period)), money(p.reference), money(p.compare)];
        if (r.prior) cells.push(money(p.prior));
        cells.push(money(p.projection), money(p.low), money(p.high));
        return cells;
      }),
      labelCols: 1,
      chart: {
        kind: 'line',
        categories: s.points.map((p) => kit.period(p.period)),
        series: [
          { name: r.reference, values: s.points.map((p) => p.reference) },
          { name: r.compare, values: s.points.map((p) => p.compare) },
          ...(r.prior ? [{ name: r.prior, values: s.points.map((p) => p.prior) }] : []),
          { name: kit.tr('trends.projection'), values: s.points.map((p) => p.projection) },
        ],
      },
    };
  });
  const landing: XSheet = {
    name: kit.tr('trends.landingTitle'),
    title: kit.tr('trends.landingTitle'),
    subtitle: kit.scope(kit.tr('trends.measure')),
    source,
    header: [
      kit.tr('trends.indicator'),
      kit.tr('trends.actualToDate'),
      kit.tr('trends.referenceYear', { version: r.reference }),
      kit.tr('trends.central'),
      kit.tr('export.low'),
      kit.tr('export.high'),
    ],
    rows: r.series.map((s) => [
      text(kit.tr(`kpis.${s.code}`)),
      money(s.landing.actualToDate),
      money(s.landing.reference),
      money(s.landing.central),
      money(s.landing.low),
      money(s.landing.high),
    ]),
    labelCols: 1,
  };
  return { page: 'TRENDS', title: kit.tr('trends.title'), sheets: [...series, landing] };
}
