import type { ReciprocityRow } from '@/backend/generated/ReciprocityRow';
import type { ReciprocityStatus } from '@/backend/generated/ReciprocityStatus';
import { EmptyState } from '@/components/ui/empty-state';
import { StatusChip, type Tone } from '@/components/ui/status-chip';
import { formatAmount, formatPeriod, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import type { Labels } from './use-consolidation';

const tone: Record<ReciprocityStatus, Tone> = {
  MATCHED: 'positive',
  WITHIN_THRESHOLD: 'neutral',
  OVER_THRESHOLD: 'negative',
};

/** Reciprocity table (EX-C11): income declared vs charge declared. */
export function ReciprocityTab({
  rows,
  labels,
  unit,
  consolidated,
}: {
  rows: ReciprocityRow[];
  labels: Labels;
  unit: Unit;
  consolidated: boolean;
}) {
  const { t, tc, locale } = useCodeT();
  if (!consolidated) {
    return (
      <EmptyState
        title={t('consolidation.reciprocity.aggregatedTitle')}
        body={t('consolidation.reciprocity.aggregatedBody')}
      />
    );
  }
  if (rows.length === 0) {
    return (
      <EmptyState
        title={t('consolidation.reciprocity.emptyTitle')}
        body={t('consolidation.reciprocity.emptyBody')}
      />
    );
  }
  const cols = ['version', 'seller', 'buyer', 'revenue', 'charge', 'eliminated', 'gap', 'status'] as const;
  return (
    <div
      tabIndex={0}
      className="scroll-region overflow-x-auto rounded-md border border-border bg-surface shadow-card"
    >
      <table className="w-full min-w-[820px] text-body" data-testid="conso-reciprocity">
        <caption className="sr-only">{t('consolidation.tabs.reciprocity')}</caption>
        <thead>
          <tr className="border-b border-border text-small text-text-3">
            {cols.map((c, i) => (
              <th
                key={c}
                scope="col"
                className={
                  i >= 3 && i <= 6 ? 'px-4 py-3 text-end font-medium' : 'px-4 py-3 text-start font-medium'
                }
              >
                {t(`consolidation.reciprocity.${c}`)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => (
            <tr
              key={`${r.version}-${r.seller}-${r.buyer}`}
              className="border-b border-border/60 last:border-b-0"
              data-testid="reciprocity-row"
              data-status={r.status}
            >
              <td className="px-4 py-2 font-medium">{r.version}</td>
              <td className="px-4 py-2">{labels.entity(r.seller)}</td>
              <td className="px-4 py-2">{labels.entity(r.buyer)}</td>
              <td className="px-4 py-2 text-end tabular">{formatAmount(r.revenue, unit)}</td>
              <td className="px-4 py-2 text-end tabular">{formatAmount(r.charge, unit)}</td>
              <td className="px-4 py-2 text-end tabular">{formatAmount(r.eliminated, unit)}</td>
              <td className="px-4 py-2 text-end font-semibold tabular">{formatAmount(r.gap, unit)}</td>
              <td className="px-4 py-2">
                <StatusChip tone={tone[r.status]}>
                  {tc(`consolidation.reciprocity.statuses.${r.status}`)}
                </StatusChip>
                {r.gapPeriods.length > 0 ? (
                  <span className="mt-1 block text-caption text-text-3">
                    {r.gapPeriods.map((p) => formatPeriod(p, locale, 'short')).join(', ')}
                  </span>
                ) : null}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
