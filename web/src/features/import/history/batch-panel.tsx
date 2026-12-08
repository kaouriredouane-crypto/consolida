import { ErrorState } from '@/components/ui/error-state';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { formatCents, formatInteger, formatMoney, formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useImportDetail } from './use-history';

/**
 * Detail of a batch: what it wrote and the trace of each line back to the
 * file (row, source code and label → group account).
 */
export function BatchPanel({
  id,
  currency,
  onClose,
}: {
  id: number | null;
  currency: string;
  onClose: () => void;
}) {
  const { t, tc, locale } = useCodeT();
  const detail = useImportDetail(id);
  const batch = detail.data?.batch;
  const drivers = batch?.kind === 'DRIVERS';
  const table = batch !== undefined && !drivers && batch.kind !== 'AMOUNTS' && batch.kind !== 'POSITIONS';
  return (
    <SidePanel
      open={id !== null}
      onOpenChange={(o) => !o && onClose()}
      title={t('import.history.detailTitle', { id: String(id ?? '') })}
      description={batch ? `${batch.fileName} · ${batch.sheet}` : undefined}
    >
      {detail.isError ? <ErrorState onRetry={() => void detail.refetch()} /> : null}
      {!detail.data && !detail.isError ? <Skeleton className="h-64 rounded-md" /> : null}
      {detail.data && batch ? (
        <div className="flex flex-col gap-5" data-testid="import-batch-detail">
          <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1.5 text-small">
            <dt className="text-text-2">{t('import.history.by')}</dt>
            <dd>
              {batch.createdBy} · {new Date(batch.createdAt).toLocaleString(locale)}
            </dd>
            <dt className="text-text-2">{t('import.history.mode')}</dt>
            <dd>{tc(`import.commit.${batch.mode}`)}</dd>
            <dt className="text-text-2">{t('import.history.facts')}</dt>
            <dd className="tabular">{formatInteger(batch.facts)}</dd>
            {batch.kind === 'AMOUNTS' ? (
              <>
                <dt className="text-text-2">{t('import.history.total')}</dt>
                <dd className="tabular">{formatMoney(batch.summary.totalCents, currency)}</dd>
              </>
            ) : null}
            {batch.summary.replaced ? (
              <>
                <dt className="text-text-2">{t('import.history.replaced')}</dt>
                <dd className="tabular">{formatInteger(batch.summary.replaced)}</dd>
              </>
            ) : null}
            {batch.summary.toClassify ? (
              <>
                <dt className="text-text-2">{t('import.history.toClassify')}</dt>
                <dd className="tabular text-warning-text">{formatInteger(batch.summary.toClassify)}</dd>
              </>
            ) : null}
            <dt className="text-text-2">{t('import.file.fingerprint')}</dt>
            <dd className="truncate font-mono text-caption" title={batch.fileSha256}>
              {batch.fileSha256.slice(0, 16)}…
            </dd>
          </dl>
          {table ? (
            <p
              className="rounded-md bg-surface-2 px-4 py-3 text-small text-text-2"
              data-testid="import-table-note"
            >
              {t('import.history.tableNote')}
            </p>
          ) : null}
          <div hidden={table}>
            <h3 className="text-h3 font-semibold">{t('import.history.trace')}</h3>
            <p className="mt-1 text-caption text-text-2">
              {t('import.history.traceHint', { shown: formatInteger(detail.data.facts.length) })}
            </p>
          </div>
          <div className={table ? 'hidden' : 'relative overflow-x-auto rounded-md border border-border'}>
            <table className="w-full min-w-[420px] text-caption" data-testid="import-trace">
              <thead className="bg-surface-2 text-text-2">
                <tr>
                  <th scope="col" className="px-2 py-1.5 text-end font-medium">
                    {t('import.checks.row')}
                  </th>
                  <th scope="col" className="px-2 py-1.5 text-start font-medium">
                    {t('import.history.source')}
                  </th>
                  <th scope="col" className="px-2 py-1.5 text-start font-medium">
                    {drivers ? t('import.drivers.driver') : t('common.account')}
                  </th>
                  <th scope="col" className="px-2 py-1.5 text-start font-medium">
                    {t('common.month')}
                  </th>
                  <th scope="col" className="px-2 py-1.5 text-end font-medium">
                    {drivers ? t('import.drivers.quantity') : t('import.history.amount')}
                  </th>
                </tr>
              </thead>
              <tbody>
                {detail.data.facts.map((f) => (
                  <tr
                    key={f.id}
                    className={
                      f.supersededBy
                        ? 'border-t border-border text-text-3 line-through'
                        : 'border-t border-border'
                    }
                  >
                    <td className="px-2 py-1.5 text-end tabular">{f.row}</td>
                    <td className="max-w-40 truncate px-2 py-1.5" title={`${f.sourceCode} ${f.sourceLabel}`}>
                      <span className="font-mono">{f.sourceCode}</span> {f.sourceLabel}
                    </td>
                    <td className="px-2 py-1.5">
                      {f.account ? (
                        <span className="font-mono">{f.account}</span>
                      ) : (
                        <span className="text-warning-text">{t('import.preview.toClassify')}</span>
                      )}
                      <span className="ms-1 text-text-3">
                        {f.entity}/{f.bu}
                      </span>
                    </td>
                    <td className="px-2 py-1.5 whitespace-nowrap">
                      {formatPeriod(f.period, locale, 'short')}
                    </td>
                    <td className="px-2 py-1.5 text-end tabular whitespace-nowrap">{formatCents(f.cents)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      ) : null}
    </SidePanel>
  );
}
