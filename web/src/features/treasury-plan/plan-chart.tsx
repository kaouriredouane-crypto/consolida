import type { TreasuryPlanView } from '@/backend/generated/TreasuryPlanView';
import { MultiLineChart } from '@/components/charts/multi-line-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { columnLabel } from './format';

/** Closing cash at the end of each column. */
export function PlanChart(props: { view: TreasuryPlanView; currency: string }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const { view } = props;
  const closing = view.lines.find((l) => l.key === 'closingCash')?.values ?? [];
  const categories = view.columns.map(columnLabel);
  return (
    <ChartFrame
      title={t('treasuryPlan.chart.title')}
      subtitle={t('treasuryPlan.chart.subtitle', {
        first: categories[0] ?? '—',
        last: categories[categories.length - 1] ?? '—',
        currency: props.currency,
      })}
      source={t('treasuryPlan.chart.source')}
      figure={t('treasury.figure', { n: 1 })}
      titleId="tp-chart-title"
    >
      <div data-testid="tp-chart">
        <MultiLineChart
          categories={categories}
          series={[{ name: tc('treasuryPlan.lines.closingCash'), values: closing }]}
          format={(v) => formatAmount(Math.round(v), unit)}
          label={t('treasuryPlan.chart.title')}
          className="h-72"
        />
      </div>
    </ChartFrame>
  );
}
