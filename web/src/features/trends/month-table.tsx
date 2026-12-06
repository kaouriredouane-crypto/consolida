import type { TrendReport } from '@/backend/generated/TrendReport';
import type { TrendSeries } from '@/backend/generated/TrendSeries';
import { formatAmount, formatPeriod, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/** The figures of the chart, month by month (accessible alternative). */
export function MonthTable({
  series,
  report,
  unit,
}: {
  series: TrendSeries;
  report: TrendReport;
  unit: Unit;
}) {
  const { t, locale } = useCodeT();
  const value = (v: number | null) => (v === null ? '—' : formatAmount(v, unit));
  const head = 'px-3 py-2 text-end caption-label text-text-3 whitespace-nowrap';
  const cell = 'px-3 py-2 text-end tabular whitespace-nowrap';
  return (
    <details className="rounded-md border border-border bg-surface shadow-card" data-testid="trend-table">
      <summary className="cursor-pointer px-5 py-3 text-small font-medium text-text hover:bg-surface-2 sm:px-6">
        {t('trends.showData')}
      </summary>
      <div tabIndex={0} className="scroll-region overflow-x-auto px-2 pb-3 sm:px-3">
        <table className="w-full min-w-[640px] text-small">
          <thead>
            <tr className="border-b border-border">
              <th scope="col" className="px-3 py-2 text-start caption-label text-text-3">
                {t('trends.month')}
              </th>
              <th scope="col" className={head}>
                {report.reference}
              </th>
              <th scope="col" className={head}>
                {report.compare}
              </th>
              {report.prior ? (
                <th scope="col" className={head}>
                  {report.prior}
                </th>
              ) : null}
              <th scope="col" className={head}>
                {t('trends.projection')}
              </th>
              <th scope="col" className={head}>
                {t('trends.band')}
              </th>
            </tr>
          </thead>
          <tbody>
            {series.points.map((p) => (
              <tr key={p.period} className="border-b border-border/60 last:border-0">
                <th scope="row" className="px-3 py-2 text-start font-medium text-text">
                  {formatPeriod(p.period, locale)}
                </th>
                <td className={`${cell} text-text-2`}>{value(p.reference)}</td>
                <td className={cell}>{value(p.compare)}</td>
                {report.prior ? <td className={`${cell} text-text-2`}>{value(p.prior)}</td> : null}
                <td className={cell}>{value(p.projection)}</td>
                <td className={`${cell} text-text-2`}>
                  {p.low !== null && p.high !== null ? `${value(p.low)} – ${value(p.high)}` : '—'}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </details>
  );
}
