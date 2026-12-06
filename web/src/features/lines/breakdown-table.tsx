import { ChevronRight } from 'lucide-react';
import type { LineRow } from '@/backend/generated/LineRow';
import { VarianceText } from '@/components/ui/variance';
import { formatAmount, formatBps, formatMoney, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  id: string;
  title: string;
  /** Heading of the first column (entity, BU…). */
  head: string;
  rows: LineRow[];
  reference: string;
  compare: string;
  labelOf: (row: LineRow) => string;
  unit: Unit;
  onOpen: (row: LineRow) => void;
}

/** One breakdown of the line (accounts, entities, BUs or an axis), largest first. */
export function BreakdownTable({
  id,
  title,
  head: first,
  rows,
  reference,
  compare,
  labelOf,
  unit,
  onOpen,
}: Props) {
  const { t } = useCodeT();
  const head = 'px-3 py-2 text-end caption-label text-text-3 whitespace-nowrap';
  const cell = 'px-3 py-2.5 text-end tabular whitespace-nowrap';
  const titleId = `${id}-title`;
  return (
    <section
      className="min-w-0 rounded-md border border-border bg-surface shadow-card"
      aria-labelledby={titleId}
      data-testid={id}
    >
      <h2 id={titleId} className="px-5 pt-4 text-h3 font-semibold text-text sm:px-6">
        {title}
      </h2>
      <div className="mt-2 overflow-x-auto px-2 pb-3 sm:px-3">
        <table className="w-full min-w-[520px] text-body">
          <thead>
            <tr className="border-b border-border">
              <th scope="col" className="px-3 py-2 text-start caption-label text-text-3">
                {first}
              </th>
              <th scope="col" className={head}>
                {compare}
              </th>
              <th scope="col" className={head}>
                {reference}
              </th>
              <th scope="col" className={head}>
                {t('common.variance')}
              </th>
              <th scope="col" className={head}>
                {t('common.variancePct')}
              </th>
              <th scope="col" className="w-8" />
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr
                key={r.code || '-'}
                className="border-b border-border/60 last:border-0 hover:bg-surface-2"
                data-testid={`${id}-row`}
                data-code={r.code}
              >
                <th scope="row" className="min-w-40 px-3 py-2.5 text-start font-medium text-text">
                  <button
                    type="button"
                    className="text-start hover:underline focus-visible:outline-2 focus-visible:outline-accent"
                    onClick={() => onOpen(r)}
                  >
                    {labelOf(r)}
                  </button>
                </th>
                <td className={cell} title={formatMoney(r.figures.compare)}>
                  {formatAmount(r.figures.compare, unit)}
                </td>
                <td className={`${cell} text-text-2`} title={formatMoney(r.figures.reference)}>
                  {formatAmount(r.figures.reference, unit)}
                </td>
                <td className={cell}>
                  {r.figures.variance === 0 ? (
                    <span className="text-text-3">{formatAmount(0, unit)}</span>
                  ) : (
                    <VarianceText favorable={r.figures.favorable}>
                      {`${r.figures.variance > 0 ? '+' : ''}${formatAmount(r.figures.variance, unit)}`}
                    </VarianceText>
                  )}
                </td>
                <td className={cell}>
                  {r.figures.variance === 0 ? (
                    <span className="text-text-3">{formatBps(r.figures.varianceBps, { signed: true })}</span>
                  ) : (
                    <VarianceText favorable={r.figures.favorable}>
                      {formatBps(r.figures.varianceBps, { signed: true })}
                    </VarianceText>
                  )}
                </td>
                <td className="px-1 text-text-3">
                  <ChevronRight className="rtl:-scale-x-100 size-4" aria-hidden="true" />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}
