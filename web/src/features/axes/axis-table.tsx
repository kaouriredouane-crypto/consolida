import { AlertTriangle, ChevronRight } from 'lucide-react';
import type { AxisReport } from '@/backend/generated/AxisReport';
import type { AxisRow } from '@/backend/generated/AxisRow';
import { VarianceText } from '@/components/ui/variance';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { formatAmount, formatBps, formatMoney, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  report: AxisReport;
  labelOf: (r: AxisRow) => string;
  labels: Labels;
  unit: Unit;
  onOpen: (r: AxisRow) => void;
}

/** Values of the axis: revenue, result, margin with its coverage, sector KPI. */
export function AxisTable({ report, labelOf, labels, unit, onOpen }: Props) {
  const { t } = useCodeT();
  const head = 'px-3 py-2 text-end caption-label text-text-3 whitespace-nowrap';
  const cell = 'px-3 py-2.5 text-end tabular whitespace-nowrap';
  const perUnit = report.perUnitAccount !== null;
  return (
    <section
      className="rounded-md border border-border bg-surface shadow-card"
      aria-labelledby="axis-table-title"
    >
      <h2 id="axis-table-title" className="px-5 pt-4 text-h3 font-semibold text-text sm:px-6">
        {t('axes.tableTitle', { axis: report.axisName ?? '' })}
      </h2>
      <div className="mt-2 overflow-x-auto px-2 pb-3 sm:px-3">
        <table className="w-full min-w-[760px] text-body" data-testid="axes-table">
          <thead>
            <tr className="border-b border-border">
              <th scope="col" className="px-3 py-2 text-start caption-label text-text-3">
                {t('axes.value')}
              </th>
              <th scope="col" className={head}>
                {labels.family('REVENUE')}
              </th>
              <th scope="col" className={head}>
                {t('axes.result', { version: report.compare })}
              </th>
              <th scope="col" className={head}>
                {t('axes.resultVariance', { version: report.reference })}
              </th>
              <th scope="col" className={head}>
                {t('axes.margin')}
              </th>
              <th scope="col" className={head}>
                {t('axes.coverage')}
              </th>
              {perUnit ? (
                <th scope="col" className={head}>
                  {t('axes.perUnit', { account: labels.account(report.perUnitAccount ?? '') })}
                </th>
              ) : null}
              <th scope="col" className="w-8" />
            </tr>
          </thead>
          <tbody>
            {report.rows.map((r) => {
              const total = r.complete.length + r.chargesOnly.length + r.revenueOnly.length;
              return (
                <tr
                  key={r.value || '-'}
                  className="border-b border-border/60 last:border-0 hover:bg-surface-2"
                  data-testid="axes-row"
                  data-value={r.value}
                >
                  <th scope="row" className="min-w-48 px-3 py-2.5 text-start font-medium text-text">
                    <button
                      type="button"
                      className="text-start hover:underline focus-visible:outline-2 focus-visible:outline-accent"
                      onClick={() => onOpen(r)}
                      data-testid="axes-open"
                    >
                      {labelOf(r)}
                    </button>
                    <span className="block text-caption font-normal text-text-3">
                      {t('axes.bus', { count: String(r.bus.length) })}
                    </span>
                  </th>
                  <td className={cell}>{formatAmount(r.compare.revenue, unit)}</td>
                  <td className={cell}>{formatAmount(r.compare.result, unit)}</td>
                  <td className={cell}>
                    <VarianceText favorable={r.favorable}>
                      {r.variance > 0 ? '+' : ''}
                      {formatAmount(r.variance, unit)}
                    </VarianceText>
                  </td>
                  <td className={`${cell} font-semibold`} data-testid="axes-margin">
                    {r.compare.marginBps !== null ? formatBps(r.compare.marginBps) : '—'}
                  </td>
                  <td className={cell}>
                    <span className="inline-flex items-center gap-1">
                      {r.partial ? (
                        <AlertTriangle className="size-3.5 text-warning" aria-hidden="true" />
                      ) : null}
                      {t('axes.coverageValue', { complete: String(r.complete.length), total: String(total) })}
                    </span>
                  </td>
                  {perUnit ? (
                    <td className={cell}>
                      {r.compare.perUnit !== null ? formatMoney(r.compare.perUnit) : '—'}
                    </td>
                  ) : null}
                  <td className="pe-2 text-text-3">
                    <ChevronRight className="rtl:-scale-x-100 size-4" aria-hidden="true" />
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      <p className="px-5 pb-4 text-caption text-text-3 sm:px-6">{t('axes.coverageHint')}</p>
    </section>
  );
}
