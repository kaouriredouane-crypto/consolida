import { Eye, Undo2 } from 'lucide-react';
import { useState } from 'react';
import type { ImportBatch } from '@/backend/generated/ImportBatch';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { formatInteger, formatMoney, formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useCan } from '@/project/use-project';
import { BatchPanel } from './batch-panel';
import { useCancelImport, useImports } from './use-history';

/** List of import batches (EX-I12, EX-I14): detail and cancellation. */
export function ImportHistory({ currency, onNew }: { currency: string; onNew: () => void }) {
  const { t, tc, locale } = useCodeT();
  const imports = useImports();
  const canEdit = useCan('EDIT_DATA');
  const cancel = useCancelImport();
  const push = useToasts((s) => s.push);
  const [detail, setDetail] = useState<number | null>(null);
  const [toCancel, setToCancel] = useState<ImportBatch | null>(null);

  if (imports.isError) return <ErrorState onRetry={() => void imports.refetch()} />;
  if (!imports.data) return <Skeleton className="h-64 rounded-md" />;
  const period = (b: ImportBatch) => {
    const p = b.summary.periods;
    if (!p.length) return '—';
    const first = formatPeriod(p[0] ?? '', locale, 'short');
    return p.length === 1 ? first : `${first} → ${formatPeriod(p[p.length - 1] ?? '', locale, 'short')}`;
  };
  return (
    <div className="rounded-lg border border-border bg-surface shadow-card">
      {imports.data.length === 0 ? (
        <EmptyState
          title={t('import.history.emptyTitle')}
          body={t('import.history.emptyBody')}
          action={
            canEdit ? (
              <Button onClick={onNew} data-testid="import-history-new">
                {t('import.history.new')}
              </Button>
            ) : undefined
          }
        />
      ) : (
        <div className="relative overflow-x-auto">
          <table className="w-full min-w-[880px] text-small" data-testid="import-history">
            <thead className="border-b border-border text-caption text-text-2">
              <tr>
                {['id', 'date', 'file', 'version', 'scope', 'periods'].map((k) => (
                  <th key={k} scope="col" className="px-4 py-2.5 text-start font-medium">
                    {tc(`import.history.cols.${k}`)}
                  </th>
                ))}
                <th scope="col" className="px-4 py-2.5 text-end font-medium">
                  {t('import.history.cols.total')}
                </th>
                <th scope="col" className="px-4 py-2.5 text-start font-medium">
                  {t('import.history.cols.status')}
                </th>
                <th scope="col" className="px-4 py-2.5 text-end font-medium">
                  <span className="sr-only">{t('settings.actions')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {imports.data.map((b) => {
                const active = b.status === 'ACTIVE';
                // Reference tables are corrected in their pages, not cancelled.
                const facts = b.kind === 'AMOUNTS' || b.kind === 'DRIVERS' || b.kind === 'POSITIONS';
                return (
                  <tr
                    key={b.id}
                    className="border-b border-border last:border-0"
                    data-testid={`import-batch-${b.id}`}
                  >
                    <td className="px-4 py-2.5 font-mono text-text-2">{b.id}</td>
                    <td className="px-4 py-2.5 whitespace-nowrap">
                      {new Date(b.createdAt).toLocaleDateString(locale)}
                      <span className="block text-caption text-text-3">{b.createdBy}</span>
                    </td>
                    <td className="max-w-56 px-4 py-2.5">
                      <span className="block truncate font-medium" title={b.fileName}>
                        {b.fileName}
                      </span>
                      <span className="block truncate text-caption text-text-3">
                        {tc(`import.kinds.${b.kind}.title`)} · {b.sheet}
                        {facts ? ` · ${tc(`import.commit.${b.mode}`)}` : ''} · {formatInteger(b.facts)}{' '}
                        {facts ? t('import.history.factsShort') : t('import.history.recordsShort')}
                      </span>
                    </td>
                    <td className="px-4 py-2.5">{b.summary.versions.join(', ')}</td>
                    <td className="px-4 py-2.5 text-text-2">
                      {b.summary.entities.join(', ')}
                      <span className="block text-caption text-text-3">{b.summary.bus.join(', ')}</span>
                    </td>
                    <td className="px-4 py-2.5 whitespace-nowrap">{period(b)}</td>
                    <td className="px-4 py-2.5 text-end tabular whitespace-nowrap">
                      {b.kind === 'AMOUNTS' ? formatMoney(b.summary.totalCents, currency) : '—'}
                    </td>
                    <td className="px-4 py-2.5">
                      {active ? (
                        <StatusChip tone="positive">{t('import.history.ACTIVE')}</StatusChip>
                      ) : (
                        <StatusChip tone="neutral">{t('import.history.CANCELLED')}</StatusChip>
                      )}
                    </td>
                    <td className="px-4 py-2.5">
                      <div className="flex justify-end gap-1">
                        <Button
                          variant="ghost"
                          size="icon"
                          aria-label={t('import.history.detail', { id: String(b.id) })}
                          onClick={() => setDetail(b.id)}
                          data-testid={`import-detail-${b.id}`}
                        >
                          <Eye aria-hidden="true" />
                        </Button>
                        {canEdit && active && facts ? (
                          <Button
                            variant="ghost"
                            size="icon"
                            aria-label={t('import.history.cancel', { id: String(b.id) })}
                            onClick={() => {
                              cancel.reset();
                              setToCancel(b);
                            }}
                            data-testid={`import-cancel-${b.id}`}
                          >
                            <Undo2 aria-hidden="true" />
                          </Button>
                        ) : null}
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
      <BatchPanel id={detail} currency={currency} onClose={() => setDetail(null)} />
      <ConfirmDialog
        open={toCancel !== null}
        title={t('import.history.cancelTitle', { id: String(toCancel?.id ?? '') })}
        body={t('import.history.cancelBody', {
          facts: formatInteger(toCancel?.facts ?? 0),
          file: toCancel?.fileName ?? '',
        })}
        confirmLabel={t('import.history.cancelConfirm')}
        cancelLabel={t('settings.cancel')}
        pending={cancel.isPending}
        error={cancel.isError ? errorMessage(t, cancel.error) : null}
        onCancel={() => setToCancel(null)}
        onConfirm={() => {
          if (!toCancel) return;
          cancel.mutate(toCancel.id, {
            onSuccess: () => {
              push({ text: t('import.history.cancelled', { id: String(toCancel.id) }) });
              setToCancel(null);
            },
          });
        }}
      />
    </div>
  );
}
