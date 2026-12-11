import { AlertTriangle, Send } from 'lucide-react';
import { useState } from 'react';
import type { Investment } from '@/backend/generated/Investment';
import type { InvestmentsRequest } from '@/backend/generated/InvestmentsRequest';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { EmptyAction } from '@/components/ui/empty-action';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { Field, Select } from '@/components/ui/field';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { useToasts } from '@/components/ui/toast';
import { money } from '@/features/assets/format';
import { BUDGET_KINDS } from '@/features/global-budget/use-global-budget';
import { useSettings } from '@/features/settings/use-settings';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { useFilters } from '@/stores/filters';
import { DotationsCard } from './dotations-card';
import { InvestmentsBand } from './investments-band';
import { ProjectEditor } from './project-editor';
import { ProjectsCard } from './projects-card';
import { useInvestmentDelete, useInvestmentPublish, useInvestments } from './use-investments';

/** Investment budget: planned projects, their payments and the depreciation they add (v1.7.1). */
export function InvestmentsPage() {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const unit = useFilters((s) => s.unit);
  const settings = useSettings();
  const structure = useStructure();
  const versions = (settings.data?.settings.versions ?? []).filter((v) => BUDGET_KINDS.includes(v.kind));
  const entities = structure.data?.entities ?? [];
  const [picked, setPicked] = useState<InvestmentsRequest | null>(null);
  const first = versions.find((v) => !v.locked) ?? versions[0];
  const request: InvestmentsRequest | null =
    picked ?? (first && entities[0] ? { version: first.code, entity: entities[0].entity.code } : null);
  const view = useInvestments(request);
  const data = view.data;
  const publish = useInvestmentPublish();
  const remove = useInvestmentDelete();
  const [editing, setEditing] = useState<Investment | 'new' | null>(null);
  const [deleting, setDeleting] = useState<Investment | null>(null);
  const [confirming, setConfirming] = useState(false);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.business'), t('nav.investments')]}
      title={t('investments.title')}
      subtitle={t('investments.subtitle')}
      actions={
        data?.canEdit ? (
          <Button onClick={() => setConfirming(true)} disabled={publish.isPending} data-testid="iv-publish">
            <Send aria-hidden="true" />
            {t('investments.publish.button')}
          </Button>
        ) : null
      }
    />
  );
  if (settings.isError || structure.isError || view.isError)
    return (
      <div className="flex flex-col gap-6">
        {header}
        <ErrorState onRetry={() => void view.refetch()} message={errorMessage(t, view.error)} />
      </div>
    );
  if (settings.data && structure.data && (versions.length === 0 || entities.length === 0))
    return (
      <div className="flex flex-col gap-6" data-testid="iv-empty">
        {header}
        <EmptyState
          title={t('investments.empty.title')}
          body={t('investments.empty.body')}
          action={<EmptyAction kind="versions" />}
        />
      </div>
    );
  if (!data || !request)
    return (
      <div className="flex flex-col gap-6" data-testid="iv-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-40 w-full" />
        <Skeleton className="h-80 w-full" />
      </div>
    );

  const node = entities.find((e) => e.entity.code === request.entity);
  const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${node?.entity.currency ?? ''}`;
  const year = versions.find((v) => v.code === request.version)?.fiscalYear ?? 0;
  const other = data.dotations.reduce((s, d) => s + d.other.reduce((a, b) => a + b, 0), 0);
  const status = data.locked
    ? t('investments.status.locked')
    : data.publishedAt
      ? t('investments.status.published', {
          date: new Date(data.publishedAt).toLocaleString(),
          author: data.publishedBy ?? '',
        })
      : t('investments.status.notPublished');
  const name = (i: Investment) => `${i.code} · ${i.label}`;
  return (
    <div className="flex flex-col gap-8" data-testid="investments">
      {header}
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2" data-testid="iv-toolbar">
        <Field label={t('globalBudget.toolbar.version')}>
          {({ id }) => (
            <Select
              id={id}
              value={request.version}
              data-testid="iv-version"
              onChange={(e) => setPicked({ ...request, version: e.target.value })}
            >
              {versions.map((v) => (
                <option key={v.code} value={v.code}>
                  {v.code} · {v.label}
                  {v.locked ? ` (${t('globalBudget.toolbar.locked')})` : ''}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('globalBudget.toolbar.entity')}>
          {({ id }) => (
            <Select
              id={id}
              value={request.entity}
              data-testid="iv-entity"
              onChange={(e) => setPicked({ ...request, entity: e.target.value })}
            >
              {entities.map((n) => (
                <option key={n.entity.code} value={n.entity.code}>
                  {n.entity.code} · {n.entity.name}
                </option>
              ))}
            </Select>
          )}
        </Field>
      </div>
      <div className="flex flex-col gap-2">
        <p className="text-small text-text-2">{t('investments.intro')}</p>
        <p className="text-caption text-text-3" data-testid="iv-status">
          {status}
        </p>
        {other !== 0 || (data.stale && data.canEdit && data.publishedAt) ? (
          <ul
            className="flex flex-col gap-1 rounded-md border border-border bg-surface px-4 py-3"
            data-testid="iv-warnings"
          >
            {data.stale && data.canEdit && data.publishedAt ? (
              <li className="flex items-start gap-2 text-small text-warning-text" data-testid="iv-stale">
                <AlertTriangle className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
                {t('investments.warnings.stale')}
              </li>
            ) : null}
            {other !== 0 ? (
              <li className="flex items-start gap-2 text-small text-warning-text" data-testid="iv-other">
                <AlertTriangle className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
                {t('investments.warnings.other', { amount: `${money(other, unit)} ${currency}` })}
              </li>
            ) : null}
          </ul>
        ) : null}
        {publish.error ? (
          <p role="alert" className="text-small text-negative" data-testid="iv-error">
            {errorMessage(t, publish.error)}
          </p>
        ) : null}
      </div>
      <InvestmentsBand view={data} year={year} />
      <ProjectsCard
        rows={data.projects}
        currency={currency}
        year={year}
        canEdit={data.canEdit}
        onAdd={() => setEditing('new')}
        onEdit={setEditing}
        onDelete={setDeleting}
      />
      <DotationsCard view={data} currency={currency} />
      {editing !== null ? (
        <ProjectEditor
          investment={editing === 'new' ? null : editing}
          version={request.version}
          entity={request.entity}
          entityVatBps={data.entityVatBps}
          onClose={() => setEditing(null)}
        />
      ) : null}
      <ConfirmDialog
        open={confirming}
        title={t('investments.publish.title', { version: request.version, entity: request.entity })}
        body={
          other !== 0
            ? `${t('investments.publish.body')} ${t('investments.publish.twice')}`
            : t('investments.publish.body')
        }
        confirmLabel={t('investments.publish.confirm')}
        cancelLabel={t('settings.cancel')}
        pending={publish.isPending}
        error={publish.isError ? errorMessage(t, publish.error) : null}
        onCancel={() => {
          publish.reset();
          setConfirming(false);
        }}
        onConfirm={() =>
          publish.mutate(request, {
            onSuccess: () => {
              push({ text: t('investments.publish.done') });
              setConfirming(false);
            },
          })
        }
      />
      <ConfirmDialog
        open={deleting !== null}
        title={t('investments.delete.title', { project: deleting ? name(deleting) : '' })}
        body={t('investments.delete.body')}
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
            { version: deleting.version, entity: deleting.entity, code: deleting.code },
            {
              onSuccess: () => {
                push({ text: t('investments.delete.done', { project: name(deleting) }) });
                setDeleting(null);
              },
            },
          );
        }}
      />
    </div>
  );
}
