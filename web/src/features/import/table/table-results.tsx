import { CheckCircle2, XCircle } from 'lucide-react';
import type { TableCheck } from '@/backend/generated/TableCheck';
import { StatusChip } from '@/components/ui/status-chip';
import { cn } from '@/lib/cn';
import { formatInteger } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { columnName } from '../wizard/config';

/** Counters and row-by-row result of a reference sheet. */
export function TableResults({ check }: { check: TableCheck }) {
  const { t, tc } = useCodeT();
  const tiles = [
    { key: 'rowsRead', value: check.rowsRead },
    { key: 'created', value: check.created },
    { key: 'updated', value: check.updated },
    { key: 'errors', value: check.errors, tone: check.errors ? 'text-negative' : '' },
  ];
  return (
    <div className="flex flex-col gap-4">
      <dl className="grid grid-cols-2 gap-3 sm:grid-cols-4" data-testid="table-counters">
        {tiles.map((tile) => (
          <div key={tile.key} className="rounded-md border border-border px-4 py-3">
            <dt className="text-caption text-text-2">{tc(`import.table.${tile.key}`)}</dt>
            <dd className={cn('mt-1 text-h2 font-semibold tabular', tile.tone)}>
              {formatInteger(tile.value)}
            </dd>
          </div>
        ))}
      </dl>
      {check.blocking ? (
        <p
          role="alert"
          className="flex items-center gap-2 rounded-md bg-negative/10 px-4 py-3 text-small text-negative-text"
          data-testid="table-blocking"
        >
          <XCircle className="size-4 shrink-0" aria-hidden="true" />
          {t('import.table.blocking')}
        </p>
      ) : (
        <p className="flex items-center gap-2 rounded-md bg-positive/10 px-4 py-3 text-small text-positive-text">
          <CheckCircle2 className="size-4 shrink-0" aria-hidden="true" />
          {t('import.table.ready')}
        </p>
      )}
      <div className="relative max-h-[420px] overflow-auto rounded-md border border-border">
        <table className="w-full min-w-[520px] text-small" data-testid="table-rows">
          <thead className="sticky top-0 bg-surface-2 text-caption text-text-2">
            <tr>
              <th scope="col" className="px-3 py-2 text-end font-medium">
                {t('import.checks.row')}
              </th>
              <th scope="col" className="px-3 py-2 text-start font-medium">
                {t('import.table.record')}
              </th>
              <th scope="col" className="px-3 py-2 text-start font-medium">
                {t('import.table.result')}
              </th>
            </tr>
          </thead>
          <tbody>
            {check.rows.map((r) => (
              <tr key={`${r.row}-${r.action}`} className="border-t border-border">
                <td className="px-3 py-2 text-end tabular">{r.row}</td>
                <td className="px-3 py-2 font-mono">{r.key || '—'}</td>
                <td className="px-3 py-2">
                  {r.error ? (
                    <span className="text-negative">
                      {tc(r.error, { row: r.value })}
                      {r.column !== null
                        ? ` · ${t('import.table.column', { column: columnName(r.column) })}`
                        : ''}
                      {r.value && r.error !== 'import.table.duplicate' ? ` · « ${r.value} »` : ''}
                    </span>
                  ) : (
                    <StatusChip tone={r.action === 'CREATE' ? 'positive' : 'neutral'}>
                      {tc(`import.table.${r.action}`)}
                    </StatusChip>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
