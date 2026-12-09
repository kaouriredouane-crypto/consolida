import type { TreasuryAmount } from '@/backend/generated/TreasuryAmount';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

/** Drill key of the core for an amount shown. */
const DRILL: Record<string, string> = {
  receivables: 'receivables',
  revenue: 'revenue',
  payables: 'payables',
  purchases: 'purchases',
  stocks: 'stocks',
  netCash: 'cash',
};

export interface TreasuryTarget {
  key: string;
  entity: string | null;
  label: string;
}

/** Balances and flows behind the indicators; each source amount is drillable. */
export function AmountsCard(props: {
  amounts: TreasuryAmount[];
  period: string;
  start: string;
  days: number;
  currency: string;
  onDrill: (t: TreasuryTarget) => void;
}) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  return (
    <ChartFrame
      title={t('treasury.amountsCard.title')}
      subtitle={t('treasury.amountsCard.subtitle', {
        start: props.start,
        period: props.period,
        days: String(props.days),
        currency: props.currency,
      })}
      source={t('treasury.amountsCard.source')}
      figure={t('treasury.figure', { n: 4 })}
      titleId="tr-amounts-title"
    >
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full min-w-[22rem] text-small" data-testid="tr-amounts">
          <caption className="sr-only">{t('treasury.amountsCard.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="px-3 py-2 text-start font-medium">
                {t('treasury.amountsCard.heading')}
              </th>
              <th scope="col" className="px-3 py-2 text-end font-medium">
                {t('treasury.amountsCard.value')}
              </th>
            </tr>
          </thead>
          <tbody>
            {props.amounts.map((a) => {
              const label = tc(`treasury.amounts.${a.key}`);
              const drill = DRILL[a.key];
              return (
                <tr
                  key={a.key}
                  className="border-t border-border hover:bg-surface-2"
                  data-testid={`tr-amount-${a.key}`}
                >
                  <th scope="row" className="px-3 py-2 text-start font-normal">
                    {label}
                  </th>
                  <td className="px-3 py-2 text-end whitespace-nowrap font-semibold tabular">
                    {a.drill && drill && a.value !== 0 ? (
                      <button
                        type="button"
                        className="rounded-sm underline-offset-2 hover:underline focus-visible:outline-2 focus-visible:outline-accent"
                        onClick={() => props.onDrill({ key: drill, entity: null, label })}
                      >
                        {formatAmount(a.value, unit)}
                      </button>
                    ) : a.value === 0 ? (
                      '—'
                    ) : (
                      formatAmount(a.value, unit)
                    )}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </ChartFrame>
  );
}
