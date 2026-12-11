import { useMemo, useState } from 'react';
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
import { errorCode, errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { IfrsBand } from './ifrs-band';
import { ifrsPage } from './ifrs-export';
import { ImpairmentTab } from './impairment-tab';
import { IfrsToolbar, type IfrsSelection } from './ifrs-toolbar';
import { ProposalsTab } from './proposals-tab';
import { RegistersTab } from './registers-tab';
import { SettingsCard } from './settings-card';
import { useIfrs, useIfrsSettingsSave } from './use-ifrs';

type Tab = 'proposals' | 'leases' | 'staff' | 'impairment' | 'settings';

/** IFRS restatements (v1.9.1): proposals cited by standard, validated by the group. */
export function IfrsPage() {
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
  const [picked, setPicked] = useState<IfrsSelection | null>(null);
  const selection = picked ?? (first ? { version: first.code, period: null } : null);
  const view = useIfrs(selection ? { ...selection, compare: null } : null);
  const data = view.data;
  const unit = useFilters((s) => s.unit);
  const [tab, setTab] = useState<Tab>('proposals');
  const saveSettings = useIfrsSettingsSave();
  const currency = data ? `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}` : '';
  const exportEntry = useMemo(
    () => (data ? { page: 'IFRS' as const, build: () => ifrsPage(data, tc, currency) } : null),
    [data, tc, currency],
  );
  useRegisterExport(exportEntry);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.steering'), t('nav.ifrs')]}
      title={t('ifrs.title')}
      subtitle={t('ifrs.subtitle')}
      actions={<ExportMenu />}
    />
  );
  const shell = (testId: string, body: React.ReactNode) => (
    <div className="flex flex-col gap-6" data-testid={testId}>
      {header}
      {body}
    </div>
  );
  if (view.isError && errorCode(view.error) === 'FORBIDDEN')
    return shell(
      'ifrs-forbidden',
      <EmptyState title={t('ifrs.forbidden.title')} body={t('ifrs.forbidden.body')} />,
    );
  if (settings.isError || view.isError)
    return shell(
      'ifrs-error',
      <ErrorState onRetry={() => void view.refetch()} message={errorMessage(t, view.error)} />,
    );
  if (settings.data && versions.length === 0)
    return shell(
      'ifrs-empty',
      <EmptyState
        title={t('ifrs.empty.title')}
        body={t('ifrs.empty.body')}
        action={<EmptyAction kind="versions" />}
      />,
    );
  if (!data || !selection)
    return shell(
      'ifrs-loading',
      <>
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-32 w-full" />
        <Skeleton className="h-96 w-full" />
      </>,
    );
  const opening =
    data.openingVersion && data.openingPeriod
      ? t('ifrs.toolbar.openingValue', { version: data.openingVersion, period: data.openingPeriod })
      : t('ifrs.toolbar.noOpening');
  return (
    <div className="flex flex-col gap-8" data-testid="ifrs">
      {header}
      <IfrsToolbar
        selection={selection}
        versions={versions}
        periods={data.periods}
        period={data.period}
        opening={opening}
        onChange={setPicked}
      />
      {data.warnings.length > 0 ? (
        <ul className="flex flex-col gap-1 text-small text-warning-text" data-testid="ifrs-warnings">
          {data.warnings.map((w, i) => (
            <li key={i}>{tc(`ifrs.warnings.${w.key}`, { value: w.value })}</li>
          ))}
        </ul>
      ) : null}
      {data.locked ? (
        <p className="text-small text-text-2" data-testid="ifrs-locked">
          {t('ifrs.locked')}
        </p>
      ) : null}
      {data.periods.length === 0 ? (
        <EmptyState title={t('ifrs.noData.title')} body={t('ifrs.noData.body')} />
      ) : (
        <IfrsBand view={data} />
      )}
      <SegmentedControl<Tab>
        label={t('ifrs.tabs.label')}
        value={tab}
        onChange={setTab}
        testId="ifrs-tabs"
        options={[
          { value: 'proposals', label: t('ifrs.tabs.proposals') },
          { value: 'leases', label: t('ifrs.tabs.leases') },
          { value: 'staff', label: t('ifrs.tabs.staff') },
          { value: 'impairment', label: t('ifrs.tabs.impairment') },
          { value: 'settings', label: t('ifrs.tabs.settings') },
        ]}
      />
      {tab === 'proposals' ? <ProposalsTab view={data} /> : null}
      {tab === 'leases' || tab === 'staff' ? <RegistersTab view={data} kind={tab} /> : null}
      {tab === 'impairment' ? <ImpairmentTab view={data} currency={data.currency} /> : null}
      {tab === 'settings' ? (
        <SettingsCard
          key={JSON.stringify(data.settings)}
          settings={data.settings}
          entities={data.entities.map((e) => e.code)}
          canEdit={data.canEditSettings}
          pending={saveSettings.isPending}
          error={saveSettings.isError ? errorMessage(t, saveSettings.error) : null}
          onSave={(s) =>
            saveSettings.mutate(s, { onSuccess: () => push({ text: t('ifrs.toasts.settingsSaved') }) })
          }
        />
      ) : null}
    </div>
  );
}
