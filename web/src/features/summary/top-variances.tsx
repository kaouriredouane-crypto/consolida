import type { VarianceItem } from '@/backend/generated/VarianceItem';
import { Amount } from '@/components/ui/amount';
import { VarianceText } from '@/components/ui/variance';
import type { Lookup } from '@/demo/use-demo';
import { formatAmount, formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { ChartFrame } from '@/components/ui/chart-frame';

interface TopVariancesProps {
  title: string;
  items: VarianceItem[];
  lookup: Lookup;
  testId: string;
}

/** Top 5 variances, account × entity (EX-D01), sorted by |variance|. */
export function TopVariances({ title, items, lookup, testId }: TopVariancesProps) {
  const { t, tc } = useCodeT();
  return (
    <ChartFrame title={title} subtitle={t('summary.topSubtitle')} source={t('common.source')}>
      <table className="w-full text-body" data-testid={testId}>
        <thead>
          <tr className="border-b border-border text-text-3">
            <th scope="col" className="caption-label py-2 text-start">
              {t('common.account')}
            </th>
            <th scope="col" className="caption-label hidden py-2 text-end sm:table-cell">
              {t('common.budget')}
            </th>
            <th scope="col" className="caption-label py-2 text-end">
              {t('common.variance')}
            </th>
            <th scope="col" className="caption-label py-2 text-end">
              {t('common.variancePct')}
            </th>
          </tr>
        </thead>
        <tbody>
          {items.map((item) => (
            <tr
              key={`${item.accountCode}-${item.entityCode}`}
              className="border-b border-border last:border-0"
            >
              <th scope="row" className="py-2.5 pe-3 text-start font-normal">
                <span className="block truncate text-text">{tc(`accounts.${item.accountCode}`)}</span>
                <span className="block text-caption text-text-3">{lookup.entityShort(item.entityCode)}</span>
              </th>
              <td className="hidden py-2.5 text-end text-text-2 sm:table-cell">
                <Amount cents={item.figures.budget} unit="kMAD" />
              </td>
              <td className="py-2.5 text-end font-medium">
                <VarianceText favorable={item.figures.favorable}>
                  {item.figures.variance > 0 ? '+' : ''}
                  {formatAmount(item.figures.variance, 'kMAD')}
                </VarianceText>
              </td>
              <td className="py-2.5 text-end">
                <VarianceText favorable={item.figures.favorable}>
                  {formatBps(item.figures.varianceBps, { signed: true })}
                </VarianceText>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </ChartFrame>
  );
}
