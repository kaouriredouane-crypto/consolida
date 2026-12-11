import { useMemo, useState } from 'react';
import type { IfrsLine } from '@/backend/generated/IfrsLine';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { EmptyAction } from '@/components/ui/empty-action';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import { ExportMenu } from '@/features/export/export-menu';
import { useRegisterExport } from '@/features/export/export-store';
import { useSettings } from '@/features/settings/use-settings';
import { StatementsToolbar, type StatementsSelection } from '@/features/statements/statements-toolbar';
import { errorCode, errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { BridgeCard } from './bridge-card';
import { EquityTab, FlowsTab } from './extra-tabs';
import { IfrsStatementTable, type IfrsStatementId } from './ifrs-statement-table';
import { IfrsStatementsBand } from './ifrs-statements-band';
import { ifrsStatementsPage } from './ifrs-statements-export';
import { useIfrsStatements } from './use-ifrs-statements';

type Tab = 'position' | 'income' | 'equity' | 'flows' | 'bridge';
type Mode = 'validated' | 'simulation';

/**
 * Consolidated IFRS statements: financial position, comprehensive income,
 * changes in equity, cash flows (v1.9.3) and bridge from CGNC.
 */
export function IfrsStatementsPage() {
  const { t, tc } = useCodeT();
  const settings = useSettings();
  const versions = settings.data?.settings.versions ?? [];
  const first =
    versions
      .filter((v) => v.kind === 'REALISE')
      .reduce<(typeof versions)[number] | undefined>(
        (best, v) => (!best || v.fiscalYear > best.fiscalYear ? v : best),
        undefined,
      ) ?? versions[0];
  const [picked, setPicked] = useState<StatementsSelection | null>(null);
  const [mode, setMode] = useState<Mode>('validated');
  const [tab, setTab] = useState<Tab>('position');
  const selection: StatementsSelection | null =
    picked ?? (first ? { version: first.code, period: null, compare: null, tab: 'sheet' } : null);
  const request = selection
    ? {
        version: selection.version,
        period: selection.period,
        compare: selection.compare,
        simulate: mode === 'simulation',
      }
    : null;
  const view = useIfrsStatements(request);
  const data = view.data;
  const unit = useFilters((s) => s.unit);
  const currency = data ? `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}` : '';
  const exportEntry = useMemo(
    () =>
      data ? { page: 'IFRS_STATEMENTS' as const, build: () => ifrsStatementsPage(data, tc, currency) } : null,
    [data, tc, currency],
  );
  useRegisterExport(exportEntry);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.steering'), t('nav.ifrsStatements')]}
      title={t('ifrsStatements.title')}
      subtitle={t('ifrsStatements.subtitle')}
      actions={<ExportMenu />}
    />
  );
  if (view.isError && errorCode(view.error) === 'FORBIDDEN')
    return (
      <div className="flex flex-col gap-6" data-testid="is-forbidden">
        {header}
        <EmptyState title={t('ifrsStatements.groupOnly.title')} body={t('ifrsStatements.groupOnly.body')} />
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
      <div className="flex flex-col gap-6" data-testid="is-empty">
        {header}
        <EmptyState
          title={t('ifrsStatements.empty.title')}
          body={t('ifrsStatements.empty.body')}
          action={<EmptyAction kind="import" />}
        />
      </div>
    );
  if (!data || !selection)
    return (
      <div className="flex flex-col gap-6" data-testid="is-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-32 w-full" />
        <Skeleton className="h-96 w-full" />
      </div>
    );

  const subtitle = (previous: string | null) =>
    t('ifrsStatements.statementSubtitle', {
      period: data.period ?? '—',
      previous: previous ?? '—',
      currency,
    });
  const statement = (
    id: IfrsStatementId,
    key: 'assets' | 'equityLiabilities' | 'income' | 'comprehensive',
    rows: IfrsLine[],
    previous: string | null,
  ) => (
    <Card>
      <CardHeader title={t(`ifrsStatements.${key}.title` as const)} subtitle={subtitle(previous)} />
      <CardBody>
        <IfrsStatementTable id={id} rows={rows} caption={t(`ifrsStatements.${key}.title` as const)} />
      </CardBody>
    </Card>
  );
  return (
    <div className="flex flex-col gap-8" data-testid="ifrs-statements">
      {header}
      <div className="flex flex-col gap-4">
        <StatementsToolbar
          selection={selection}
          versions={versions}
          periods={data.periods}
          period={data.period}
          compare={data.compare}
          onChange={setPicked}
          showTab={false}
          testPrefix="is"
        />
        <SegmentedControl<Mode>
          label={t('ifrsStatements.mode.label')}
          value={mode}
          onChange={setMode}
          testId="is-mode"
          options={[
            { value: 'validated', label: t('ifrsStatements.mode.validated') },
            { value: 'simulation', label: t('ifrsStatements.mode.simulation') },
          ]}
        />
      </div>
      {data.warnings.length > 0 ? (
        <ul className="flex flex-col gap-1 text-small text-warning-text" data-testid="is-warnings">
          {data.warnings.map((w, i) => (
            <li key={i}>{tc(`ifrsStatements.warnings.${w.key}`, { value: w.value })}</li>
          ))}
        </ul>
      ) : null}
      {data.periods.length === 0 ? (
        <EmptyState title={t('ifrsStatements.noData.title')} body={t('ifrsStatements.noData.body')} />
      ) : (
        <IfrsStatementsBand view={data} />
      )}
      <SegmentedControl<Tab>
        label={t('ifrsStatements.tabs.label')}
        value={tab}
        onChange={setTab}
        testId="is-tabs"
        options={[
          { value: 'position', label: t('ifrsStatements.tabs.position') },
          { value: 'income', label: t('ifrsStatements.tabs.income') },
          { value: 'equity', label: t('ifrsStatements.tabs.equity') },
          { value: 'flows', label: t('ifrsStatements.tabs.flows') },
          { value: 'bridge', label: t('ifrsStatements.tabs.bridge') },
        ]}
      />
      {tab === 'position' ? (
        <div className="grid grid-cols-1 gap-6 2xl:grid-cols-2">
          {statement('ASSETS', 'assets', data.assets, data.compareSheetPeriod)}
          {statement(
            'EQUITY_LIABILITIES',
            'equityLiabilities',
            data.equityLiabilities,
            data.compareSheetPeriod,
          )}
        </div>
      ) : null}
      {tab === 'income' ? (
        <div className="grid grid-cols-1 gap-6 2xl:grid-cols-2">
          {statement('INCOME', 'income', data.income, data.compareIncomePeriod)}
          {statement('OCI', 'comprehensive', data.comprehensive, data.compareIncomePeriod)}
        </div>
      ) : null}
      {tab === 'equity' ? <EquityTab view={data} currency={currency} /> : null}
      {tab === 'flows' ? <FlowsTab view={data} currency={currency} /> : null}
      {tab === 'bridge' ? (
        <BridgeCard
          bridge={data.bridge}
          subtitle={t('ifrsStatements.bridge.subtitle', { period: data.period ?? '—', currency })}
        />
      ) : null}
    </div>
  );
}
