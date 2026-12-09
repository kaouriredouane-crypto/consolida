import type { ReceivablesView } from '@/backend/generated/ReceivablesView';
import { ChartFrame } from '@/components/ui/chart-frame';
import { StatusChip } from '@/components/ui/status-chip';
import { money, shortDate } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { sourceKey } from './format';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';

/** Customer data against the balance: receivables 3421 to 3425 and credits 4421. */
export function ReconciliationCard({ view, currency }: { view: ReceivablesView; currency: string }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const gap = (cents: number) => (
    <td className={`${CELL} ${cents !== 0 ? 'font-medium text-warning-text' : 'text-text-3'}`}>
      {money(cents, unit)}
    </td>
  );
  return (
    <ChartFrame
      title={t('receivables.reco.title')}
      subtitle={t('receivables.reco.subtitle', { currency })}
      source={t('receivables.reco.source', { version: view.version, period: view.period ?? '—' })}
      figure={t('receivables.figure', { n: 5 })}
      titleId="rc-reco-title"
    >
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full text-small" data-testid="rc-reco">
          <caption className="sr-only">{t('receivables.reco.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="sticky start-0 bg-surface px-3 py-2 text-start font-medium">
                {t('receivables.aging.entity')}
              </th>
              <th scope="col" className="px-3 py-2 text-start font-medium">
                {t('receivables.reco.sourceCol')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.reco.data')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.reco.balance')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.reco.gap')}
              </th>
              <th scope="col" className={`${HEAD} border-s border-border`}>
                {t('receivables.reco.creditData')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.reco.creditBalance')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.reco.gap')}
              </th>
            </tr>
          </thead>
          <tbody>
            {view.entities.map((e) => (
              <tr key={e.entity} className="border-t border-border" data-testid={`rc-reco-${e.entity}`}>
                <th
                  scope="row"
                  className="sticky start-0 min-w-40 bg-surface px-3 py-2 text-start font-medium"
                >
                  {e.entity} · {e.name}
                </th>
                <td className="px-3 py-2 whitespace-nowrap">
                  <StatusChip tone={e.source === null ? 'neutral' : 'accent'}>
                    {tc(sourceKey(e.source))}
                  </StatusChip>
                  {e.asOf ? <span className="ms-2 text-caption text-text-3">{shortDate(e.asOf)}</span> : null}
                </td>
                <td className={CELL}>{money(e.amounts.debit, unit)}</td>
                <td className={CELL}>{money(e.balance, unit)}</td>
                {gap(e.gap)}
                <td className={`${CELL} border-s border-border`}>{money(-e.amounts.credit, unit)}</td>
                <td className={CELL}>{money(e.balanceCredit, unit)}</td>
                {gap(e.creditGap)}
              </tr>
            ))}
            <tr className="border-t border-rule-strong font-semibold" data-testid="rc-reco-total">
              <th scope="row" className="sticky start-0 bg-surface px-3 py-2 text-start" colSpan={4}>
                {t('receivables.aging.total')}
              </th>
              {gap(view.gap)}
              <td className="border-s border-border" colSpan={2} />
              {gap(view.creditGap)}
            </tr>
          </tbody>
        </table>
      </div>
    </ChartFrame>
  );
}
