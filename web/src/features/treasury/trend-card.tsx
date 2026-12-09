import type { TreasuryPoint } from '@/backend/generated/TreasuryPoint';
import { MultiLineChart } from '@/components/charts/multi-line-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { formatDays } from './format';

/** Monthly path of the delays (days) and of net cash. */
export function TrendCard(props: { series: TreasuryPoint[]; currency: string }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const periods = props.series.map((p) => p.period);
  const first = periods[0] ?? '—';
  const last = periods[periods.length - 1] ?? '—';
  return (
    <div className="grid grid-cols-1 gap-8 xl:grid-cols-2">
      <ChartFrame
        title={t('treasury.delaysCard.title')}
        subtitle={t('treasury.delaysCard.subtitle', { first, last })}
        source={t('treasury.source')}
        figure={t('treasury.figure', { n: 1 })}
        titleId="tr-delays-title"
      >
        <div data-testid="tr-delays">
          <MultiLineChart
            categories={periods}
            series={[
              { name: tc('treasury.indicators.dso'), values: props.series.map((p) => p.dso) },
              { name: tc('treasury.indicators.dpo'), values: props.series.map((p) => p.dpo) },
              { name: tc('treasury.indicators.dio'), values: props.series.map((p) => p.dio) },
            ]}
            format={(v) => formatDays(tc, Math.round(v))}
            label={t('treasury.delaysCard.title')}
            className="h-72"
          />
        </div>
      </ChartFrame>
      <ChartFrame
        title={t('treasury.cashCard.title')}
        subtitle={t('treasury.cashCard.subtitle', { first, last, currency: props.currency })}
        source={t('treasury.source')}
        figure={t('treasury.figure', { n: 2 })}
        titleId="tr-cash-title"
      >
        <div data-testid="tr-cash">
          <MultiLineChart
            categories={periods}
            series={[{ name: tc('treasury.indicators.netCash'), values: props.series.map((p) => p.netCash) }]}
            format={(v) => formatAmount(Math.round(v), unit)}
            label={t('treasury.cashCard.title')}
            className="h-72"
          />
        </div>
      </ChartFrame>
    </div>
  );
}
