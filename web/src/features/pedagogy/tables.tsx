import type { PedagogyView } from '@/backend/generated/PedagogyView';
import { StatusChip } from '@/components/ui/status-chip';
import { formatAmount, formatHours, formatInteger } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

export function TypesTable({ view }: { view: PedagogyView }) {
  const { t, tc } = useCodeT();
  return (
    <table className="mt-4 w-full text-small">
      <thead>
        <tr className="border-b border-border text-text-3">
          <th scope="col" className="caption-label py-2 text-start">
            {t('pedagogy.sessionType')}
          </th>
          <th scope="col" className="caption-label py-2 text-end">
            {t('pedagogy.groups')}
          </th>
          <th scope="col" className="caption-label py-2 text-end">
            {t('pedagogy.hours')}
          </th>
          <th scope="col" className="caption-label hidden py-2 text-end sm:table-cell">
            {t('pedagogy.vacataires')}
          </th>
          <th scope="col" className="caption-label py-2 text-end">
            {t('pedagogy.cost')} (k MAD)
          </th>
        </tr>
      </thead>
      <tbody>
        {view.byType.map((x) => (
          <tr key={x.sessionType} className="border-b border-border last:border-0">
            <th scope="row" className="py-2 text-start font-normal">
              {tc(`pedagogy.sessionTypes.${x.sessionType}`)}
            </th>
            <td className="py-2 text-end tabular">{formatInteger(x.groups)}</td>
            <td className="py-2 text-end tabular">{formatHours(x.hours)}</td>
            <td className="hidden py-2 text-end text-text-2 tabular sm:table-cell">
              {formatHours(x.hoursVacataires)}
            </td>
            <td className="py-2 text-end tabular">{formatAmount(x.cost, 'kMAD')}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

export function CohortsTable({ view, programName }: { view: PedagogyView; programName: string }) {
  const { t, tc } = useCodeT();
  return (
    <div className="overflow-x-auto">
      <table className="w-full min-w-[560px] text-body">
        <thead>
          <tr className="border-b border-border text-text-3">
            <th scope="col" className="caption-label py-2 text-start">
              {t('pedagogy.cohort')}
            </th>
            <th scope="col" className="caption-label py-2 text-start">
              {t('pedagogy.curriculum')}
            </th>
            <th scope="col" className="caption-label py-2 text-end">
              {t('pedagogy.headcount')}
            </th>
            <th scope="col" className="caption-label py-2 text-end">
              {t('pedagogy.hours')}
            </th>
            <th scope="col" className="caption-label py-2 text-end">
              {t('pedagogy.cost')} (k MAD)
            </th>
          </tr>
        </thead>
        <tbody>
          {view.cohorts.map((c) => (
            <tr key={c.level} className="h-[var(--row-height)] border-b border-border last:border-0">
              <th scope="row" className="text-start font-medium">
                {programName} {c.level}
              </th>
              <td>
                <StatusChip tone={c.curriculum === 'NEW' ? 'accent' : 'neutral'}>
                  {tc(`pedagogy.curricula.${c.curriculum}`)}
                </StatusChip>
              </td>
              <td className="text-end tabular">{formatInteger(c.headcount)}</td>
              <td className="text-end tabular">{formatHours(c.hours)}</td>
              <td className="text-end tabular">{formatAmount(c.cost, 'kMAD')}</td>
            </tr>
          ))}
        </tbody>
        <tfoot>
          <tr className="border-t border-t-text-3/50 font-semibold">
            <th scope="row" className="py-2.5 text-start">
              {t('common.total')}
            </th>
            <td />
            <td className="py-2.5 text-end tabular">{formatInteger(view.totals.headcount)}</td>
            <td className="py-2.5 text-end tabular">{formatHours(view.totals.hours)}</td>
            <td className="py-2.5 text-end tabular">{formatAmount(view.cohortsNetCost, 'kMAD')}</td>
          </tr>
        </tfoot>
      </table>
    </div>
  );
}
