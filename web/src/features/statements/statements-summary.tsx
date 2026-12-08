import { AlertTriangle } from 'lucide-react';
import type { StatementsView } from '@/backend/generated/StatementsView';
import { StatusChip } from '@/components/ui/status-chip';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

const net = (rows: StatementsView['assets'], key: string) => rows.find((r) => r.key === key)?.net ?? 0;

/** Balance of the statements, comparative used, warnings of the core. */
export function StatementsSummary({ view }: { view: StatementsView }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const gap = net(view.assets, 'totalAssets') - net(view.liabilities, 'totalLiabilities');
  return (
    <div
      className="flex flex-col gap-2 rounded-md border border-border bg-surface px-4 py-3"
      data-testid="st-summary"
    >
      <p className="flex flex-wrap items-center gap-2 text-small text-text-2">
        {gap === 0 ? (
          <StatusChip tone="positive">{t('statements.status.balanced')}</StatusChip>
        ) : (
          <StatusChip tone="warning">
            {t('statements.status.unbalanced', { amount: formatAmount(gap, unit) })}
          </StatusChip>
        )}
        <span className="text-caption text-text-2" data-testid="st-compare-note">
          {view.compare
            ? t('statements.status.compare', {
                version: view.compare,
                sheet: view.compareSheetPeriod ?? '—',
                income: view.compareIncomePeriod ?? '—',
              })
            : t('statements.status.noCompare')}
        </span>
      </p>
      {view.warnings.length > 0 ? (
        <ul className="flex flex-col gap-1" data-testid="st-warnings">
          {view.warnings.map((w) => (
            <li key={`${w.key}-${w.value}`} className="flex items-start gap-2 text-small text-warning-text">
              <AlertTriangle className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
              {tc(`statements.warnings.${w.key}`, { value: w.value })}
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}
