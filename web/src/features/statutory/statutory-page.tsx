import { useMemo, useState } from 'react';
import type { Link } from '@/backend/generated/Link';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { EmptyAction } from '@/components/ui/empty-action';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import { useToasts } from '@/components/ui/toast';
import { ExportMenu } from '@/features/export/export-menu';
import { useRegisterExport } from '@/features/export/export-store';
import { useSettings } from '@/features/settings/use-settings';
import { StatementTable } from '@/features/statements/statement-table';
import { StatementsSummary } from '@/features/statements/statements-summary';
import { StatementsToolbar, type StatementsSelection } from '@/features/statements/statements-toolbar';
import { errorCode, errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { linkLabel } from './format';
import { JournalCard } from './journal-card';
import { LinkDialog } from './link-dialog';
import { PerimeterCard } from './perimeter-card';
import { RegisterCard } from './register-card';
import { StatutoryBand } from './statutory-band';
import { statutoryPage } from './statutory-export';
import { useParticipationDelete, useParticipationSave, useStatutory } from './use-statutory';

type Tab = 'perimeter' | 'sheet' | 'income' | 'journal' | 'register';

/** Statutory consolidation CGNC (v1.9.0): perimeter, statements, journal and register. */
export function StatutoryPage() {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const settings = useSettings();
  const versions = settings.data?.settings.versions ?? [];
  const actuals = versions.filter((v) => v.kind === 'REALISE');
  const first =
    actuals.reduce<(typeof versions)[number] | undefined>(
      (best, v) => (!best || v.fiscalYear > best.fiscalYear ? v : best),
      undefined,
    ) ?? versions[0];
  const [picked, setPicked] = useState<StatementsSelection | null>(null);
  const selection: StatementsSelection | null =
    picked ?? (first ? { version: first.code, period: null, compare: null, tab: 'sheet' } : null);
  const request = selection
    ? { version: selection.version, period: selection.period, compare: selection.compare }
    : null;
  const view = useStatutory(request);
  const data = view.data;
  const unit = useFilters((s) => s.unit);
  const [tab, setTab] = useState<Tab>('perimeter');
  const [editing, setEditing] = useState<{ link: Link | null } | null>(null);
  const [deleting, setDeleting] = useState<Link | null>(null);
  const save = useParticipationSave();
  const remove = useParticipationDelete();
  const currency = data ? `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}` : '';
  const exportEntry = useMemo(
    () => (data ? { page: 'STATUTORY' as const, build: () => statutoryPage(data, tc, currency) } : null),
    [data, tc, currency],
  );
  useRegisterExport(exportEntry);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.steering'), t('nav.statutory')]}
      title={t('statutory.title')}
      subtitle={t('statutory.subtitle')}
      actions={<ExportMenu />}
    />
  );
  if (view.isError && errorCode(view.error) === 'FORBIDDEN')
    return (
      <div className="flex flex-col gap-6" data-testid="sc-forbidden">
        {header}
        <EmptyState title={t('statutory.groupOnly.title')} body={t('statutory.groupOnly.body')} />
      </div>
    );
  if (settings.isError || view.isError)
    return (
      <div className="flex flex-col gap-6">
        {header}
        <ErrorState onRetry={() => void view.refetch()} message={errorMessage(t, view.error)} />
      </div>
    );
  if (settings.data && versions.length === 0)
    return (
      <div className="flex flex-col gap-6" data-testid="sc-empty">
        {header}
        <EmptyState
          title={t('statutory.empty.title')}
          body={t('statutory.empty.body')}
          action={<EmptyAction kind="versions" />}
        />
      </div>
    );
  if (!data || !selection)
    return (
      <div className="flex flex-col gap-6" data-testid="sc-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-32 w-full" />
        <Skeleton className="h-96 w-full" />
      </div>
    );

  const subtitle = (key: string, period: string | null) =>
    tc(key, { period: data.period ?? '—', previous: period ?? '—', currency });
  const statement = (kind: 'ASSETS' | 'LIABILITIES' | 'INCOME', key: string, period: string | null) => {
    const rows = kind === 'ASSETS' ? data.assets : kind === 'LIABILITIES' ? data.liabilities : data.income;
    return (
      <Card>
        <CardHeader
          title={tc(`statements.${key}.title`)}
          subtitle={subtitle(`statements.${key}.subtitle`, period)}
        />
        <CardBody>
          <StatementTable statement={kind} rows={rows} caption={tc(`statements.${key}.title`)} />
        </CardBody>
      </Card>
    );
  };
  return (
    <div className="flex flex-col gap-8" data-testid="statutory">
      {header}
      <StatementsToolbar
        selection={selection}
        versions={versions}
        periods={data.periods}
        period={data.period}
        compare={data.compare}
        onChange={setPicked}
        showTab={false}
        testPrefix="sc"
      />
      {data.periods.length === 0 ? (
        <EmptyState title={t('statutory.noData.title')} body={t('statutory.noData.body')} />
      ) : (
        <>
          <StatementsSummary view={{ ...data, unmapped: [] }} />
          <StatutoryBand view={data} />
        </>
      )}
      <SegmentedControl<Tab>
        label={t('statutory.tabs.label')}
        value={tab}
        onChange={setTab}
        testId="sc-tabs"
        options={[
          { value: 'perimeter', label: t('statutory.tabs.perimeter') },
          { value: 'sheet', label: t('statutory.tabs.sheet') },
          { value: 'income', label: t('statutory.tabs.income') },
          { value: 'journal', label: t('statutory.tabs.journal') },
          { value: 'register', label: t('statutory.tabs.register') },
        ]}
      />
      {tab === 'perimeter' ? <PerimeterCard view={data} /> : null}
      {tab === 'sheet' ? (
        <div className="grid grid-cols-1 gap-6 2xl:grid-cols-2">
          {statement('ASSETS', 'assets', data.compareSheetPeriod)}
          {statement('LIABILITIES', 'liabilities', data.compareSheetPeriod)}
        </div>
      ) : null}
      {tab === 'income' ? statement('INCOME', 'income', data.compareIncomePeriod) : null}
      {tab === 'journal' ? <JournalCard view={data} /> : null}
      {tab === 'register' ? (
        <RegisterCard
          links={data.links}
          canEdit={data.canEdit}
          onAdd={() => setEditing({ link: null })}
          onEdit={(link) => setEditing({ link })}
          onDelete={setDeleting}
        />
      ) : null}
      {editing ? (
        <LinkDialog
          initial={editing.link}
          entities={data.entities}
          pending={save.isPending}
          error={save.isError ? errorMessage(t, save.error) : null}
          onClose={() => {
            save.reset();
            setEditing(null);
          }}
          onSubmit={(link) =>
            save.mutate(
              {
                previous: editing.link
                  ? { holder: editing.link.holder, subsidiary: editing.link.subsidiary }
                  : null,
                link,
              },
              {
                onSuccess: () => {
                  push({ text: t('statutory.toasts.saved', { link: linkLabel(link) }) });
                  setEditing(null);
                },
              },
            )
          }
        />
      ) : null}
      <ConfirmDialog
        open={deleting !== null}
        title={t('statutory.deleteDialog.title', { link: deleting ? linkLabel(deleting) : '' })}
        body={t('statutory.deleteDialog.body')}
        confirmLabel={t('statutory.deleteDialog.confirm')}
        cancelLabel={t('settings.cancel')}
        pending={remove.isPending}
        error={remove.isError ? errorMessage(t, remove.error) : null}
        onCancel={() => {
          remove.reset();
          setDeleting(null);
        }}
        onConfirm={() => {
          if (!deleting) return;
          const label = linkLabel(deleting);
          remove.mutate(
            { holder: deleting.holder, subsidiary: deleting.subsidiary },
            {
              onSuccess: () => {
                push({ text: t('statutory.toasts.deleted', { link: label }) });
                setDeleting(null);
              },
            },
          );
        }}
      />
    </div>
  );
}
