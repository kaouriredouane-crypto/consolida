import { AlertTriangle } from 'lucide-react';
import { useMemo, useState } from 'react';
import type { Asset } from '@/backend/generated/Asset';
import type { AssetsRequest } from '@/backend/generated/AssetsRequest';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { EmptyAction } from '@/components/ui/empty-action';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { useToasts } from '@/components/ui/toast';
import { useSettings } from '@/features/settings/use-settings';
import { errorMessage } from '@/lib/errors';
import { ExportMenu } from '@/features/export/export-menu';
import { useRegisterExport } from '@/features/export/export-store';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { AssetEditor } from './asset-editor';
import { AssetPlan } from './asset-plan';
import { AssetsBand } from './assets-band';
import { AssetsToolbar } from './assets-toolbar';
import { ReconciliationCard } from './reconciliation-card';
import { RegisterCard } from './register-card';
import { RubricsTable } from './rubrics-table';
import { useAssetDelete, useAssets } from './use-assets';
import { assetsPage } from './assets-export';

/** Fixed assets: table of movements, register and reconciliation with the balance (v1.7.0). */
export function AssetsPage() {
  const { t, tc, i18n } = useCodeT();
  const push = useToasts((s) => s.push);
  const settings = useSettings();
  const versions = settings.data?.settings.versions ?? [];
  const actuals = versions.filter((v) => v.kind === 'REALISE');
  const first = actuals.reduce<(typeof versions)[number] | undefined>(
    (best, v) => (!best || v.fiscalYear > best.fiscalYear ? v : best),
    undefined,
  );
  const [picked, setPicked] = useState<AssetsRequest | null>(null);
  const request: AssetsRequest | null =
    picked ?? (first ? { version: first.code, period: null, entity: null } : null);
  const view = useAssets(request);
  const data = view.data;
  const unit = useFilters((s) => s.unit);
  const exportEntry = useMemo(() => {
    if (!data) return null;
    const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
    return { page: 'ASSETS' as const, build: () => assetsPage(data, tc, currency, i18n.language === 'en') };
  }, [data, tc, unit, i18n.language]);
  useRegisterExport(exportEntry);
  const remove = useAssetDelete();
  const [editing, setEditing] = useState<Asset | 'new' | null>(null);
  const [deleting, setDeleting] = useState<Asset | null>(null);
  const [planned, setPlanned] = useState<Asset | null>(null);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.steering'), t('nav.assets')]}
      title={t('assets.title')}
      subtitle={t('assets.subtitle')}
      actions={<ExportMenu />}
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
      <div className="flex flex-col gap-6" data-testid="as-empty">
        {header}
        <EmptyState
          title={t('assets.empty.title')}
          body={t('assets.empty.body')}
          action={<EmptyAction kind="import" />}
        />
      </div>
    );
  if (!data || !request)
    return (
      <div className="flex flex-col gap-6" data-testid="as-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-40 w-full" />
        <Skeleton className="h-80 w-full" />
      </div>
    );

  const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
  const editable = data.entities.filter((e) => e.canEdit);
  const defaultEntity =
    (data.entity && editable.some((e) => e.entity === data.entity) ? data.entity : editable[0]?.entity) ?? '';
  return (
    <div className="flex flex-col gap-8" data-testid="assets">
      {header}
      <AssetsToolbar
        request={request}
        actuals={actuals}
        periods={data.periods}
        period={data.period}
        entities={data.entities}
        onChange={setPicked}
      />
      {data.periods.length === 0 ? (
        <EmptyState title={t('statements.noData.title')} body={t('statements.noData.body')} />
      ) : (
        <>
          {data.warnings.length > 0 ? (
            <ul
              className="flex flex-col gap-1 rounded-md border border-border bg-surface px-4 py-3"
              data-testid="as-warnings"
            >
              {data.warnings.map((w) => (
                <li
                  key={`${w.key}-${w.value}`}
                  className="flex items-start gap-2 text-small text-warning-text"
                >
                  <AlertTriangle className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
                  {tc(`balance.warnings.${w.key}`, { value: w.value })}
                </li>
              ))}
            </ul>
          ) : null}
          <AssetsBand view={data} />
          <RubricsTable view={data} currency={currency} />
          <ReconciliationCard view={data} currency={currency} />
          <RegisterCard
            rows={data.assets}
            currency={currency}
            canAdd={editable.length > 0}
            onAdd={() => setEditing('new')}
            onEdit={setEditing}
            onDelete={setDeleting}
            onPlan={setPlanned}
          />
        </>
      )}
      {editing !== null ? (
        <AssetEditor
          asset={editing === 'new' ? null : editing}
          entities={data.entities}
          defaultEntity={defaultEntity}
          onClose={() => setEditing(null)}
        />
      ) : null}
      <ConfirmDialog
        open={deleting !== null}
        title={t('assets.delete.title', { asset: deleting ? `${deleting.code} · ${deleting.label}` : '' })}
        body={t('assets.delete.body')}
        confirmLabel={t('assets.delete.confirm')}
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
            { entity: deleting.entity, code: deleting.code },
            {
              onSuccess: () => {
                push({ text: t('assets.delete.done', { asset: `${deleting.code} · ${deleting.label}` }) });
                setDeleting(null);
              },
            },
          );
        }}
      />
      <AssetPlan asset={planned} onClose={() => setPlanned(null)} />
    </div>
  );
}
