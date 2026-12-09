import type { ReceivablePoint } from '@/backend/generated/ReceivablePoint';
import { MultiLineChart } from '@/components/charts/multi-line-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatDays } from '@/features/treasury/format';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

/** Twelve month ends: outstanding and overdue, and the DSO of the ledgers. */
export function ReceivablesTrend(props: { series: ReceivablePoint[]; currency: string }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const periods = props.series.map((p) => p.period);
  const first = periods[0] ?? '—';
  const last = periods[periods.length - 1] ?? '—';
  const hasDso = props.series.some((p) => p.dso !== null);
  return (
    <div className="grid grid-cols-1 gap-8 xl:grid-cols-2">
      <ChartFrame
        title={t('receivables.trend.title')}
        subtitle={t('receivables.trend.subtitle', { first, last, currency: props.currency })}
        source={t('receivables.trend.source')}
        figure={t('receivables.figure', { n: 3 })}
        titleId="rc-trend-title"
      >
        <div data-testid="rc-trend">
          <MultiLineChart
            categories={periods}
            series={[
              { name: t('receivables.kpis.total'), values: props.series.map((p) => p.total) },
              { name: t('receivables.kpis.overdue'), values: props.series.map((p) => p.overdue) },
            ]}
            format={(v) => formatAmount(Math.round(v), unit)}
            label={t('receivables.trend.title')}
            className="h-72"
          />
        </div>
      </ChartFrame>
      <ChartFrame
        title={t('receivables.trend.dsoTitle')}
        subtitle={t('receivables.trend.dsoSubtitle', { first, last })}
        source={t('receivables.trend.dsoSource')}
        figure={t('receivables.figure', { n: 4 })}
        titleId="rc-dso-title"
      >
        <div data-testid="rc-dso">
          {hasDso ? (
            <MultiLineChart
              categories={periods}
              series={[{ name: t('receivables.kpis.dso'), values: props.series.map((p) => p.dso) }]}
              format={(v) => formatDays(tc, Math.round(v))}
              label={t('receivables.trend.dsoTitle')}
              className="h-72"
            />
          ) : (
            <p className="py-8 text-small text-text-3">{t('receivables.kpis.dsoNone')}</p>
          )}
        </div>
      </ChartFrame>
    </div>
  );
}
