import type { CgncContribution } from '@/backend/generated/CgncContribution';
import { BarChart } from '@/components/charts/bar-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const COLUMNS = ['revenue', 'valueAdded', 'ebitda', 'netResult'] as const;

/** Contribution of each entity after eliminations; adds up to the group. */
export function ContributionCard(props: {
  rows: CgncContribution[];
  total: CgncContribution;
  period: string;
  currency: string;
}) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const amount = (cents: number) => (cents === 0 ? '—' : formatAmount(cents, unit));
  const sorted = [...props.rows].sort((a, b) => b.netResult - a.netResult);
  return (
    <ChartFrame
      title={t('cgncDashboard.contributionCard.title')}
      subtitle={t('cgncDashboard.contributionCard.subtitle', {
        period: props.period,
        currency: props.currency,
      })}
      source={t('cgncDashboard.contributionCard.source')}
      figure={t('cgncDashboard.figure', { n: 3 })}
      titleId="cd-contribution-title"
    >
      <div className="flex flex-col gap-4" data-testid="cd-contribution">
        <BarChart
          categories={sorted.map((r) => r.name || r.entity)}
          series={[
            {
              name: t('cgncDashboard.contribution.netResult'),
              values: sorted.map((r) => r.netResult),
              color: 0,
            },
          ]}
          format={(v) => formatAmount(v, unit)}
          label={t('cgncDashboard.contributionCard.title')}
          horizontal
          className="h-56"
        />
        <div
          tabIndex={0}
          className="scroll-region overflow-x-auto rounded-md border border-border bg-surface"
        >
          <table className="w-full min-w-[36rem] text-small" data-testid="cd-contribution-table">
            <caption className="sr-only">{t('cgncDashboard.contributionCard.title')}</caption>
            <thead className="text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('cgncDashboard.contribution.entity')}
                </th>
                {COLUMNS.map((c) => (
                  <th key={c} scope="col" className="px-3 py-2 text-end font-medium">
                    {t(`cgncDashboard.contribution.${c}`)}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {sorted.map((r) => (
                <tr key={r.entity} className="border-t border-border hover:bg-surface-2">
                  <th scope="row" className="px-3 py-2 text-start font-normal">
                    <span className="font-medium">{r.entity}</span>
                    {r.name ? <span className="text-text-2"> · {r.name}</span> : null}
                  </th>
                  {COLUMNS.map((c) => (
                    <td key={c} className={CELL}>
                      {amount(r[c])}
                    </td>
                  ))}
                </tr>
              ))}
              <tr
                className="border-t-2 border-border bg-surface-2 font-semibold"
                data-testid="cd-contribution-total"
              >
                <th scope="row" className="px-3 py-2 text-start">
                  {t('cgncDashboard.contribution.total')}
                </th>
                {COLUMNS.map((c) => (
                  <td key={c} className={CELL}>
                    {amount(props.total[c])}
                  </td>
                ))}
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </ChartFrame>
  );
}
