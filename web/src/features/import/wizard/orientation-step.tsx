import { CheckCircle2 } from 'lucide-react';
import type { Orientation } from '@/backend/generated/Orientation';
import { StatusChip } from '@/components/ui/status-chip';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import { columnName, hasPeriod, orientationOf } from './config';
import { usePeriodText } from './period-text';
import { useWizard } from './store';

const OPTIONS: readonly Orientation[] = ['MONTHS_IN_COLUMNS', 'MONTHS_IN_ROWS', 'PERIOD_COLUMN'];

/** Step 3: how the months are laid out, deduced from the columns. */
export function OrientationStep() {
  const { t, tc } = useCodeT();
  const periodText = usePeriodText();
  const { config, stage } = useWizard();
  if (!config || !stage) return null;
  const current = orientationOf(config.columns);
  const periods = config.columns.filter((c) => hasPeriod(c.field) && c.period);
  return (
    <div className="flex flex-col gap-5">
      <div>
        <h2 className="text-h2 font-semibold">{t('import.orientation.title')}</h2>
        <p className="mt-1 text-small text-text-2">{t('import.orientation.subtitle')}</p>
      </div>
      <ul className="grid gap-3 lg:grid-cols-3" data-testid="import-orientation">
        {OPTIONS.map((o) => {
          const active = o === current;
          return (
            <li
              key={o}
              aria-current={active || undefined}
              className={cn(
                'rounded-md border p-4',
                active ? 'border-accent bg-accent-soft' : 'border-border bg-surface opacity-70',
              )}
            >
              {active ? (
                <StatusChip tone="accent" className="mb-2">
                  {o === stage.analysis.orientation
                    ? t('import.orientation.detected')
                    : t('import.orientation.chosen')}
                </StatusChip>
              ) : (
                <span className="mb-2 block h-6" aria-hidden="true" />
              )}
              <p className="text-body font-semibold">{tc(`import.orientation.${o}`)}</p>
              <p className="mt-1 text-small text-text-2">{tc(`import.orientation.${o}_hint`)}</p>
            </li>
          );
        })}
      </ul>
      <ul className="flex flex-col gap-2 text-small text-text-2">
        <li className="flex items-center gap-2">
          <CheckCircle2 className="size-4 shrink-0 text-positive" aria-hidden="true" />
          {t('import.orientation.header', {
            row: String(config.headerRow),
            first: String(config.firstRow),
            last: String(config.lastRow),
          })}
        </li>
        {periods.length ? (
          <li className="flex items-center gap-2">
            <CheckCircle2 className="size-4 shrink-0 text-positive" aria-hidden="true" />
            {t('import.orientation.periods', { count: String(periods.length) })}
          </li>
        ) : null}
      </ul>
      {periods.length ? (
        <div className="flex flex-wrap gap-1.5">
          {periods.map((c) => (
            <span key={c.index} className="rounded-sm bg-surface-2 px-2 py-1 text-caption text-text-2">
              {columnName(c.index)} « {c.header} » →{' '}
              <span className="font-medium text-text">{periodText(c.period)}</span>
            </span>
          ))}
        </div>
      ) : null}
      <p className="text-caption text-text-3">{t('import.orientation.change')}</p>
    </div>
  );
}
