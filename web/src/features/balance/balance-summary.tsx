import { AlertTriangle } from 'lucide-react';
import type { BalanceView } from '@/backend/generated/BalanceView';
import { StatusChip } from '@/components/ui/status-chip';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

/** Status of the balance: balanced or not, gaps, warnings of the core. */
export function BalanceSummary({ view }: { view: BalanceView }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const balanced = view.total.consolidated === 0;
  const gaps = view.pairs.filter((p) => p.gap !== 0).length;
  return (
    <div
      className="flex flex-col gap-2 rounded-md border border-border bg-surface px-4 py-3"
      data-testid="bal-summary"
    >
      <p className="flex flex-wrap items-center gap-2 text-small text-text-2">
        {balanced ? (
          <StatusChip tone="positive">{t('balance.status.balanced')}</StatusChip>
        ) : (
          <StatusChip tone="warning">
            {t('balance.status.unbalanced', {
              amount: formatAmount(view.total.consolidated, unit),
            })}
          </StatusChip>
        )}
        {gaps > 0 ? (
          <StatusChip tone="warning">{t('balance.status.gaps', { count: gaps })}</StatusChip>
        ) : view.pairs.length > 0 ? (
          <StatusChip tone="positive">{t('balance.status.reciprocal')}</StatusChip>
        ) : null}
        <span className="text-caption text-text-3">
          {t('balance.status.closing', { period: view.period ?? '—' })} · {t('balance.status.sign')}
        </span>
      </p>
      {view.warnings.length > 0 ? (
        <ul className="flex flex-col gap-1" data-testid="bal-warnings">
          {view.warnings.map((w) => (
            <li key={`${w.key}-${w.value}`} className="flex items-start gap-2 text-small text-warning-text">
              <AlertTriangle className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
              {tc(`balance.warnings.${w.key}`, { value: w.value })}
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}
