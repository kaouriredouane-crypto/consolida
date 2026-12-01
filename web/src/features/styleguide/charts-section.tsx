import { useCallback } from 'react';
import type { DemoSnapshot } from '@/backend';
import { BarChart } from '@/components/charts/bar-chart';
import { HeatmapChart } from '@/components/charts/heatmap-chart';
import { TrendChart } from '@/components/charts/trend-chart';
import { WaterfallChart } from '@/components/charts/waterfall-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { KpiCard } from '@/components/ui/kpi-card';
import type { Lookup } from '@/demo/use-demo';
import { formatAmount, formatBps, formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

export function ChartsSection({ data, lookup }: { data: DemoSnapshot; lookup: Lookup }) {
  const { t, tc, locale } = useCodeT();
  const s = data.summary;
  const source = t('common.source');
  const families = [...new Set(s.heatmap.map((c) => c.family))];
  const entities = [...new Set(s.heatmap.map((c) => c.entityCode))];
  const bus = data.structure.entities
    .flatMap((e) => e.bus)
    .filter((b) => b.budgetRevenue > 0 && b.code !== 'SIE')
    .sort((a, b) => b.budgetRevenue - a.budgetRevenue);
  const mmad = useCallback((v: number) => formatAmount(v, 'MMAD'), []);
  const labelOf = useCallback(
    (code: string) =>
      ['BUDGET', 'ACTUAL', 'OTHERS', 'IC_DIFF'].includes(code)
        ? tc(`steps.${code}`)
        : lookup.entityShort(code),
    [tc, lookup],
  );
  const kpi = s.kpis[0];
  return (
    <section aria-labelledby="sg-charts" className="flex flex-col gap-4">
      <h2 id="sg-charts" className="text-h2 font-semibold">
        {t('styleguide.charts')}
      </h2>
      <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
        {kpi ? (
          <KpiCard
            className="lg:col-span-4"
            label={tc(`kpis.${kpi.code}`)}
            value={`${formatAmount(kpi.actual * 100, 'MMAD')} M MAD`}
            variance={`+${formatAmount(kpi.variance * 100, 'MMAD')} M MAD`}
            variancePct={formatBps(kpi.varianceBps, { signed: true })}
            favorable={kpi.favorable}
            up={kpi.variance >= 0}
            budget={`${formatAmount(kpi.budget * 100, 'MMAD')} M MAD`}
            sparkActual={kpi.sparkActual}
            sparkBudget={kpi.sparkBudget}
          />
        ) : null}
        <ChartFrame
          className="lg:col-span-8"
          title={t('styleguide.trendTitle')}
          subtitle={t('styleguide.trendSubtitle')}
          source={source}
        >
          <TrendChart
            className="h-56"
            label={t('styleguide.trendTitle')}
            periods={s.revenueTrend.map((p) => formatPeriod(p.period, locale, 'short'))}
            series={[
              { name: t('common.budget'), role: 'budget', values: s.revenueTrend.map((p) => p.budget) },
              { name: t('common.actual'), role: 'actual', values: s.revenueTrend.map((p) => p.actual) },
            ]}
          />
        </ChartFrame>
        <ChartFrame
          className="lg:col-span-7"
          title={t('styleguide.heatmapTitle')}
          subtitle={t('styleguide.heatmapSubtitle')}
          source={source}
        >
          <HeatmapChart
            className="h-80"
            label={t('styleguide.heatmapTitle')}
            rows={entities}
            columns={families}
            rowLabel={lookup.entityShort}
            columnLabel={(f) => tc(`families.${f}`)}
            points={s.heatmap.map((c) => ({
              row: c.entityCode,
              column: c.family,
              bps: c.figures.budget === 0 ? null : c.figures.varianceBps,
            }))}
          />
        </ChartFrame>
        <ChartFrame
          className="lg:col-span-5"
          title={t('styleguide.barsTitle')}
          subtitle={t('styleguide.barsSubtitle')}
          source={source}
        >
          <BarChart
            className="h-64"
            horizontal
            label={t('styleguide.barsTitle')}
            categories={bus.map((b) => b.name)}
            format={mmad}
            series={[{ name: t('common.budget'), values: bus.map((b) => b.budgetRevenue), color: 0 }]}
          />
        </ChartFrame>
        <ChartFrame
          className="lg:col-span-12"
          title={t('summary.waterfallTitle')}
          subtitle={t('summary.waterfallSubtitle')}
          source={source}
        >
          <WaterfallChart
            className="h-64"
            steps={s.waterfallByEntity}
            labelOf={labelOf}
            label={t('summary.waterfallTitle')}
          />
        </ChartFrame>
      </div>
    </section>
  );
}
