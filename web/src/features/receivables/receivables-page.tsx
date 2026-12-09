import { AlertTriangle } from 'lucide-react';
import { useState } from 'react';
import type { ReceivableSource } from '@/backend/generated/ReceivableSource';
import type { ReceivablesRequest } from '@/backend/generated/ReceivablesRequest';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { useToasts } from '@/components/ui/toast';
import { shortDate } from '@/features/assets/format';
import { useSettings } from '@/features/settings/use-settings';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { AgingCard } from './aging-card';
import { DebtorsCard } from './debtors-card';
import { ReceivablesBand } from './receivables-band';
import { ReceivablesToolbar } from './receivables-toolbar';
import { ReconciliationCard } from './reconciliation-card';
import { SourcesCard } from './sources-card';
import { ReceivablesTrend } from './trend-card';
import { useReceivables, useReceivablesDelete } from './use-receivables';

/** Customer accounts: aged balance, debtors, DSO and reconciliation with the balance (v1.8.0). */
export function ReceivablesPage() {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const settings = useSettings();
  const versions = settings.data?.settings.versions ?? [];
  const actuals = versions.filter((v) => v.kind === 'REALISE');
  const first = actuals.reduce<(typeof versions)[number] | undefined>(
    (best, v) => (!best || v.fiscalYear > best.fiscalYear ? v : best),
    undefined,
  );
  const [picked, setPicked] = useState<ReceivablesRequest | null>(null);
  const request: ReceivablesRequest | null =
    picked ?? (first ? { version: first.code, period: null, entity: null } : null);
  const view = useReceivables(request);
  const data = view.data;
  const unit = useFilters((s) => s.unit);
  const remove = useReceivablesDelete();
  const [deleting, setDeleting] = useState<ReceivableSource | null>(null);
  const deletingLabel = deleting
    ? `${deleting.entity} · ${tc(deleting.kind === 'AGED' ? 'receivables.sources.aged' : 'receivables.sources.ledger')}${deleting.date ? ` ${shortDate(deleting.date)}` : ''}`
    : '';

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.steering'), t('nav.receivables')]}
      title={t('receivables.title')}
      subtitle={t('receivables.subtitle')}
    />
  );
  if (settings.isError || view.isError)
    return (
      <div className="flex flex-col gap-6">
        {header}
        <ErrorState onRetry={() => void view.refetch()} message={errorMessage(t, view.error)} />
      </div>
    );
  if (settings.data && actuals.length === 0)
    return (
      <div className="flex flex-col gap-6" data-testid="rc-empty">
        {header}
        <EmptyState title={t('receivables.empty.title')} body={t('receivables.empty.body')} />
      </div>
    );
  if (!data || !request)
    return (
      <div className="flex flex-col gap-6" data-testid="rc-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-40 w-full" />
        <Skeleton className="h-80 w-full" />
      </div>
    );

  const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
  const noData = data.entities.every((e) => e.source === null);
  // The empty state below already says that no customer data is imported.
  const warnings = data.warnings.filter((w) => !(noData && w.key === 'noReceivables'));
  return (
    <div className="flex flex-col gap-8" data-testid="receivables">
      {header}
      <ReceivablesToolbar
        request={request}
        actuals={actuals}
        periods={data.periods}
        period={data.period}
        entities={data.entities}
        onChange={setPicked}
      />
      {warnings.length > 0 ? (
        <ul
          className="flex flex-col gap-1 rounded-md border border-border bg-surface px-4 py-3"
          data-testid="rc-warnings"
        >
          {warnings.map((w) => (
            <li key={`${w.key}-${w.value}`} className="flex items-start gap-2 text-small text-warning-text">
              <AlertTriangle className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
              {tc(`balance.warnings.${w.key}`, { value: w.value })}
            </li>
          ))}
        </ul>
      ) : null}
      {noData ? (
        <EmptyState title={t('receivables.noData.title')} body={t('receivables.noData.body')} />
      ) : (
        <>
          <ReceivablesBand view={data} />
          <AgingCard view={data} currency={currency} />
          <DebtorsCard view={data} currency={currency} />
          <ReceivablesTrend series={data.trend} currency={currency} />
          <ReconciliationCard view={data} currency={currency} />
        </>
      )}
      <SourcesCard sources={data.sources} onDelete={setDeleting} />
      <ConfirmDialog
        open={deleting !== null}
        title={t('receivables.delete.title', { source: deletingLabel })}
        body={t('receivables.delete.body')}
        confirmLabel={t('receivables.delete.confirm')}
        cancelLabel={t('settings.cancel')}
        pending={remove.isPending}
        error={remove.isError ? errorMessage(t, remove.error) : null}
        onCancel={() => {
          remove.reset();
          setDeleting(null);
        }}
        onConfirm={() => {
          if (!deleting) return;
          remove.mutate(
            {
              entity: deleting.entity,
              kind: deleting.kind,
              date: deleting.kind === 'AGED' ? deleting.date : null,
            },
            {
              onSuccess: () => {
                push({ text: t('receivables.delete.done', { source: deletingLabel }) });
                setDeleting(null);
              },
            },
          );
        }}
      />
    </div>
  );
}
