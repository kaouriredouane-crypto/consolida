import { EyeOff } from 'lucide-react';
import type { ReceivablesView } from '@/backend/generated/ReceivablesView';
import { ChartFrame } from '@/components/ui/chart-frame';
import { money } from '@/features/assets/format';
import { formatDays } from '@/features/treasury/format';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';

/** Largest debtors of the scope; names only for the roles allowed to see them (law 09-08). */
export function DebtorsCard({ view, currency }: { view: ReceivablesView; currency: string }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const masked = view.customers.some((c) => c.name === null);
  return (
    <ChartFrame
      title={t('receivables.debtors.title')}
      subtitle={t('receivables.debtors.subtitle', {
        shown: view.customers.length,
        total: view.customerCount,
        currency,
      })}
      source={t('receivables.debtors.source')}
      figure={t('receivables.figure', { n: 2 })}
      titleId="rc-debtors-title"
    >
      {masked ? (
        <p className="mb-3 flex items-center gap-2 text-small text-text-2" data-testid="rc-masked">
          <EyeOff className="size-4 shrink-0" aria-hidden="true" />
          {t('receivables.debtors.masked')}
        </p>
      ) : null}
      {view.customers.length === 0 ? (
        <p className="text-small text-text-3">{t('receivables.debtors.none')}</p>
      ) : (
        <div
          tabIndex={0}
          className="scroll-region max-h-[28rem] overflow-auto rounded-md border border-border bg-surface"
        >
          <table className="w-full text-small" data-testid="rc-debtors">
            <caption className="sr-only">{t('receivables.debtors.title')}</caption>
            <thead className="sticky top-0 z-10 bg-surface text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  #
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('receivables.debtors.customer')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.debtors.total')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.debtors.overdue')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.debtors.over90')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.debtors.share')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.debtors.dso')}
                </th>
              </tr>
            </thead>
            <tbody>
              {view.customers.map((c, i) => (
                <tr
                  key={`${c.entity}|${c.customer}`}
                  className="border-t border-border"
                  data-testid={`rc-debtor-${c.entity}-${c.customer}`}
                >
                  <td className="px-3 py-2 tabular text-text-3">{i + 1}</td>
                  <th scope="row" className="min-w-48 px-3 py-2 text-start font-medium">
                    <span className="me-2 font-mono text-caption text-text-3">
                      {c.entity} · {c.customer}
                    </span>
                    {c.name ?? <span className="text-text-3 italic">{t('receivables.debtors.hidden')}</span>}
                  </th>
                  <td className={CELL}>{money(c.amounts.total, unit)}</td>
                  <td className={CELL}>{money(c.amounts.overdue, unit)}</td>
                  <td className={`${CELL} ${c.amounts.over90 > 0 ? 'font-medium text-negative-text' : ''}`}>
                    {money(c.amounts.over90, unit)}
                  </td>
                  <td className={CELL}>{formatBps(c.shareBps)}</td>
                  <td className={`${CELL} text-text-2`}>{formatDays(tc, c.amounts.dso)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </ChartFrame>
  );
}
