import type { ReceivablesView } from '@/backend/generated/ReceivablesView';
import { BarChart } from '@/components/charts/bar-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { money, shortDate } from '@/features/assets/format';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { BUCKET_KEYS } from './format';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';

/** Aged balance: one stacked bar per bucket (by entity) and the table behind it. */
export function AgingCard({ view, currency }: { view: ReceivablesView; currency: string }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const withData = view.entities.filter((e) => e.source !== null);
  const buckets = BUCKET_KEYS.map((k) => t(`receivables.buckets.${k}`));
  const rows = [
    ...withData.map((e) => ({ key: e.entity, label: `${e.entity} · ${e.name}`, a: e.amounts })),
    { key: 'total', label: t('receivables.aging.total'), a: view.total },
  ];
  return (
    <ChartFrame
      title={t('receivables.aging.title')}
      subtitle={t('receivables.aging.subtitle', { closing: shortDate(view.closing), currency })}
      source={t('receivables.aging.source')}
      figure={t('receivables.figure', { n: 1 })}
      titleId="rc-aging-title"
    >
      <div data-testid="rc-aging-chart">
        <BarChart
          categories={buckets}
          series={withData.map((e, i) => ({
            name: e.entity,
            values: e.amounts.buckets,
            color: i,
            stack: 'aging',
          }))}
          format={(v) => formatAmount(Math.round(v), unit)}
          label={t('receivables.aging.title')}
          showLegend={withData.length > 1}
          className="h-72"
        />
      </div>
      <div
        tabIndex={0}
        className="scroll-region mt-4 overflow-x-auto rounded-md border border-border bg-surface"
      >
        <table className="w-full text-small" data-testid="rc-aging">
          <caption className="sr-only">{t('receivables.aging.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="sticky start-0 bg-surface px-3 py-2 text-start font-medium">
                {t('receivables.aging.entity')}
              </th>
              {buckets.map((b) => (
                <th key={b} scope="col" className={HEAD}>
                  {b}
                </th>
              ))}
              <th scope="col" className={HEAD}>
                {t('receivables.aging.credit')}
              </th>
              <th scope="col" className={`${HEAD} border-s border-border`}>
                {t('receivables.aging.total')}
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => {
              const total = r.key === 'total';
              return (
                <tr
                  key={r.key}
                  className={`border-t ${total ? 'border-rule-strong font-semibold' : 'border-border'}`}
                  data-testid={`rc-aging-${r.key}`}
                >
                  <th
                    scope="row"
                    className="sticky start-0 min-w-40 bg-surface px-3 py-2 text-start font-medium"
                  >
                    {r.label}
                  </th>
                  {r.a.buckets.map((v, i) => (
                    <td
                      key={BUCKET_KEYS[i]}
                      className={`${CELL} ${i >= 4 && v > 0 ? 'text-negative-text' : ''}`}
                    >
                      {money(v, unit)}
                    </td>
                  ))}
                  <td className={`${CELL} text-text-3`}>{money(r.a.credit, unit)}</td>
                  <td className={`${CELL} border-s border-border`}>{money(r.a.total, unit)}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </ChartFrame>
  );
}
