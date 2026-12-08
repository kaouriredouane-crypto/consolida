import { AlertTriangle } from 'lucide-react';
import type { CgncDashboardView } from '@/backend/generated/CgncDashboardView';
import { useCodeT } from '@/lib/i18n-helpers';

/** Comparative used and warnings of the core. */
export function DashboardNotes({ view }: { view: CgncDashboardView }) {
  const { t, tc } = useCodeT();
  return (
    <div
      className="flex flex-col gap-2 rounded-md border border-border bg-surface px-4 py-3"
      data-testid="cd-summary"
    >
      <p className="text-caption text-text-2" data-testid="cd-compare-note">
        {view.compare
          ? t('statements.status.compare', {
              version: view.compare,
              sheet: view.compareSheetPeriod ?? '—',
              income: view.compareIncomePeriod ?? '—',
            })
          : t('statements.status.noCompare')}
      </p>
      {view.warnings.length > 0 ? (
        <ul className="flex flex-col gap-1" data-testid="cd-warnings">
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
