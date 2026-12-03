import { AlertTriangle, CheckCircle2, XCircle } from 'lucide-react';
import { StatusChip } from '@/components/ui/status-chip';
import { cn } from '@/lib/cn';
import { formatInteger, formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { columnName } from './config';
import { useDrivers, useWizard } from './store';

const SHOWN = 200;

/** Step 7: counters, the list of findings and the total reconciliation. */
export function ChecksStep({ currency }: { currency: string }) {
  const { t, tc } = useCodeT();
  const { check } = useWizard();
  const drivers = useDrivers();
  if (!check) return null;
  const errors = check.counts.filter((c) => c.severity === 'ERROR').reduce((n, c) => n + c.count, 0);
  const warnings = check.counts.filter((c) => c.severity === 'WARNING').reduce((n, c) => n + c.count, 0);
  const gap = check.fileTotal === null ? null : check.importedTotal - check.fileTotal;
  const tiles = [
    { key: 'records', value: formatInteger(check.records) },
    { key: 'rowsRead', value: formatInteger(check.rowsRead) },
    { key: 'rowsIgnored', value: formatInteger(check.rowsIgnored) },
    { key: 'errors', value: formatInteger(errors), tone: errors ? 'text-negative' : '' },
    { key: 'warnings', value: formatInteger(warnings), tone: warnings ? 'text-warning-text' : '' },
  ];
  return (
    <div className="flex flex-col gap-5">
      <div>
        <h2 className="text-h2 font-semibold">{t('import.checks.title')}</h2>
        <p className="mt-1 text-small text-text-2">{t('import.checks.subtitle')}</p>
      </div>
      <dl className="grid grid-cols-2 gap-3 sm:grid-cols-5" data-testid="import-counters">
        {tiles.map((tile) => (
          <div key={tile.key} className="rounded-md border border-border px-4 py-3">
            <dt className="text-caption text-text-2">{tc(`import.checks.${tile.key}`)}</dt>
            <dd className={cn('mt-1 text-h2 font-semibold tabular', tile.tone)}>{tile.value}</dd>
          </div>
        ))}
      </dl>
      {/* Quantities of different drivers do not add up: no total check. */}
      <div
        className={cn(
          'flex items-start gap-3 rounded-md px-4 py-3 text-small',
          gap === null ? 'bg-surface-2' : gap === 0 ? 'bg-positive/10' : 'bg-warning/12',
          drivers && 'hidden',
        )}
        data-testid="import-total"
      >
        {gap === 0 ? (
          <CheckCircle2 className="mt-0.5 size-4 shrink-0 text-positive" aria-hidden="true" />
        ) : (
          <AlertTriangle className="mt-0.5 size-4 shrink-0 text-warning-text" aria-hidden="true" />
        )}
        <p>
          {gap === null
            ? t('import.checks.noFileTotal', { imported: formatMoney(check.importedTotal, currency) })
            : gap === 0
              ? t('import.checks.totalOk', { imported: formatMoney(check.importedTotal, currency) })
              : t('import.checks.totalGap', {
                  file: formatMoney(check.fileTotal ?? 0, currency),
                  imported: formatMoney(check.importedTotal, currency),
                  gap: formatMoney(gap, currency),
                })}
        </p>
      </div>
      {check.counts.length ? (
        <ul className="flex flex-wrap gap-2" data-testid="import-issue-counts">
          {check.counts.map((c) => (
            <li key={`${c.severity}-${c.key}`}>
              <StatusChip tone={c.severity === 'ERROR' ? 'negative' : 'warning'}>
                {tc(c.key)} · {formatInteger(c.count)}
              </StatusChip>
            </li>
          ))}
        </ul>
      ) : (
        <p className="flex items-center gap-2 text-small text-positive-text" data-testid="import-no-issue">
          <CheckCircle2 className="size-4" aria-hidden="true" />
          {t('import.checks.clean')}
        </p>
      )}
      {check.issues.length ? (
        <div className="relative overflow-x-auto rounded-md border border-border">
          <table className="w-full min-w-[560px] text-small" data-testid="import-issues">
            <thead className="bg-surface-2 text-caption text-text-2">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('import.checks.severity')}
                </th>
                <th scope="col" className="px-3 py-2 text-end font-medium">
                  {t('import.checks.row')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('import.checks.column')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('import.checks.message')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('import.checks.value')}
                </th>
              </tr>
            </thead>
            <tbody>
              {check.issues.slice(0, SHOWN).map((issue, i) => (
                <tr key={i} className="border-t border-border">
                  <td className="px-3 py-2">
                    {issue.severity === 'ERROR' ? (
                      <XCircle className="size-4 text-negative" aria-label={t('import.checks.error')} />
                    ) : (
                      <AlertTriangle
                        className="size-4 text-warning-text"
                        aria-label={t('import.checks.warning')}
                      />
                    )}
                  </td>
                  <td className="px-3 py-2 text-end tabular">{issue.row ?? '—'}</td>
                  <td className="px-3 py-2">{issue.column === null ? '—' : columnName(issue.column)}</td>
                  <td className="px-3 py-2">{tc(issue.key)}</td>
                  <td
                    className="max-w-48 truncate px-3 py-2 font-mono text-caption text-text-2"
                    title={issue.value}
                  >
                    {issue.value || '—'}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          {check.issues.length > SHOWN ||
          check.counts.reduce((n, c) => n + c.count, 0) > check.issues.length ? (
            <p className="border-t border-border px-3 py-2 text-caption text-text-3">
              {t('import.checks.truncated')}
            </p>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
