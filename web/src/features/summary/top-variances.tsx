import { ChevronRight } from 'lucide-react';
import type { TopVariance } from '@/backend/generated/TopVariance';
import { Amount } from '@/components/ui/amount';
import { ChartFrame } from '@/components/ui/chart-frame';
import { VarianceText } from '@/components/ui/variance';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { formatAmount, formatBps, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  title: string;
  subtitle: string;
  source: string;
  items: TopVariance[];
  reference: string;
  labels: Labels;
  unit: Unit;
  testId: string;
  onOpen: (item: TopVariance) => void;
  figure?: string | undefined;
}

/** Top 5 variances, account × entity (EX-D01), sorted by |variance|. */
export function TopVariances({
  title,
  subtitle,
  source,
  items,
  reference,
  labels,
  unit,
  testId,
  onOpen,
  figure,
}: Props) {
  const { t } = useCodeT();
  return (
    <ChartFrame title={title} subtitle={subtitle} source={source} figure={figure}>
      {items.length === 0 ? (
        <p className="py-6 text-center text-small text-text-2" data-testid={`${testId}-empty`}>
          {t('summary.topEmpty')}
        </p>
      ) : (
        <table className="w-full text-body" data-testid={testId}>
          <thead>
            <tr className="border-b border-border text-text-3">
              <th scope="col" className="caption-label py-2 text-start">
                {t('common.account')}
              </th>
              <th
                scope="col"
                className="caption-label hidden py-2 ps-4 text-end whitespace-nowrap sm:table-cell"
              >
                {reference}
              </th>
              <th scope="col" className="caption-label py-2 ps-4 text-end whitespace-nowrap">
                {t('common.variance')}
              </th>
              <th scope="col" className="caption-label py-2 ps-4 text-end whitespace-nowrap">
                {t('common.variancePct')}
              </th>
              <th scope="col" className="w-6 ps-2">
                <span className="sr-only">{t('common.details')}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {items.map((item) => (
              <tr
                key={`${item.account}-${item.entity}`}
                className="group cursor-pointer border-b border-border last:border-0 hover:bg-surface-2"
                data-flight-scope
                onClick={() => onOpen(item)}
              >
                <th scope="row" className="w-full max-w-0 py-2.5 pe-3 text-start font-normal">
                  <button
                    type="button"
                    className="line-clamp-2 block w-full text-start text-text focus-visible:outline-2 focus-visible:outline-accent"
                    onClick={(e) => {
                      e.stopPropagation();
                      onOpen(item);
                    }}
                    data-testid={`${testId}-row`}
                  >
                    {labels.account(item.account)}
                  </button>
                  <span className="block truncate text-caption text-text-3">
                    {labels.entity(item.entity)}
                  </span>
                </th>
                <td className="hidden py-2.5 ps-4 text-end whitespace-nowrap text-text-2 tabular sm:table-cell">
                  <Amount cents={item.reference} unit={unit} />
                </td>
                <td
                  className="py-2.5 ps-4 text-end font-medium whitespace-nowrap tabular"
                  data-flight-origin="variance"
                >
                  <VarianceText favorable={item.favorable}>
                    {item.variance > 0 ? '+' : ''}
                    {formatAmount(item.variance, unit)}
                  </VarianceText>
                </td>
                <td className="py-2.5 ps-4 text-end whitespace-nowrap tabular">
                  <VarianceText favorable={item.favorable}>
                    {formatBps(item.varianceBps, { signed: true })}
                  </VarianceText>
                </td>
                <td className="py-2.5 ps-2 text-end">
                  <ChevronRight
                    className="rtl:-scale-x-100 ms-auto size-4 text-text-3 group-hover:text-text"
                    aria-hidden="true"
                  />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </ChartFrame>
  );
}
