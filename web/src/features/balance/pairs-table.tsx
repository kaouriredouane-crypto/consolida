import type { BalanceView } from '@/backend/generated/BalanceView';
import { StatusChip } from '@/components/ui/status-chip';
import { formatAmount, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

const show = (unit: Unit) => (cents: number) => (cents === 0 ? '—' : formatAmount(cents, unit));

/** Reciprocity of the intragroup balances, pair by pair (CLAUDE.md §6.3). */
export function PairsTable({ view }: { view: BalanceView }) {
  const { t } = useCodeT();
  const amount = show(useFilters((s) => s.unit));
  return (
    <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
      <table className="w-full min-w-[40rem] text-small" data-testid="bal-pairs">
        <caption className="sr-only">{t('balance.pairs.title')}</caption>
        <thead className="text-caption text-text-3">
          <tr>
            <th scope="col" className="px-3 py-2 text-start font-medium">
              {t('balance.pairs.side')}
            </th>
            <th scope="col" className="px-3 py-2 text-start font-medium">
              {t('balance.pairs.pair')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium">
              {t('balance.pairs.first')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium">
              {t('balance.pairs.second')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium">
              {t('balance.pairs.eliminated')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium">
              {t('balance.pairs.gap')}
            </th>
          </tr>
        </thead>
        <tbody>
          {view.pairs.map((p) => (
            <tr
              key={`${p.side}-${p.first}-${p.second}`}
              className="border-t border-border"
              data-testid={`bal-pair-${p.side}-${p.first}-${p.second}`}
            >
              <td className="px-3 py-2 text-text-2">{t(`balance.pairs.sides.${p.side}`)}</td>
              <th scope="row" className="px-3 py-2 text-start font-medium">
                {p.first} ↔ {p.second}
              </th>
              <td className="px-3 py-2 text-end tabular">{amount(p.firstCents)}</td>
              <td className="px-3 py-2 text-end tabular">{amount(p.secondCents)}</td>
              <td className="px-3 py-2 text-end tabular">{amount(p.eliminated)}</td>
              <td className="px-3 py-2 text-end">
                {p.gap === 0 ? (
                  <StatusChip tone="positive">{t('balance.pairs.matched')}</StatusChip>
                ) : (
                  <span className="inline-flex items-center gap-2">
                    <span className="tabular font-semibold text-negative">{amount(p.gap)}</span>
                    <StatusChip tone="warning">{t('balance.pairs.gapChip')}</StatusChip>
                  </span>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
