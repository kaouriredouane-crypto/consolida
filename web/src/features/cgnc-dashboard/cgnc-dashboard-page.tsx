import { useMemo, useState } from 'react';
import { EmptyAction } from '@/components/ui/empty-action';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { useSettings } from '@/features/settings/use-settings';
import type { StatementTarget } from '@/features/statements/statement-table';
import { StatementsDrill } from '@/features/statements/statements-drill';
import { StatementsToolbar, type StatementsSelection } from '@/features/statements/statements-toolbar';
import { errorMessage } from '@/lib/errors';
import { ExportMenu } from '@/features/export/export-menu';
import { useRegisterExport } from '@/features/export/export-store';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { CascadeCard } from './cascade-card';
import { ContributionCard } from './contribution-card';
import { DashboardNotes } from './dashboard-notes';
import { EsgCard } from './esg-card';
import { IndicatorBand } from './indicator-band';
import { StructureCard } from './structure-card';
import { useCgncDashboard } from './use-cgnc-dashboard';
import { cgncDashboardPage } from './cgnc-dashboard-export';

/** Consolidated dashboard N / N-1 (v1.5.2). */
export function CgncDashboardPage() {
  const { t, tc } = useCodeT();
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
    picked ?? (first ? { version: first.code, period: null, compare: null, tab: 'income' } : null);
  const request = selection
    ? { version: selection.version, period: selection.period, compare: selection.compare }
    : null;
  const view = useCgncDashboard(request);
  const [target, setTarget] = useState<StatementTarget | null>(null);
  const data = view.data;
  const unit = useFilters((s) => s.unit);
  const exportEntry = useMemo(() => {
    if (!data) return null;
    const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
    return { page: 'CGNC_DASHBOARD' as const, build: () => cgncDashboardPage(data, tc, currency) };
  }, [data, tc, unit]);
  useRegisterExport(exportEntry);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.steering'), t('nav.cgncDashboard')]}
      title={t('cgncDashboard.title')}
      subtitle={t('cgncDashboard.subtitle')}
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
  if (settings.data && versions.length === 0)
    return (
      <div className="flex flex-col gap-6" data-testid="cd-empty">
        {header}
        <EmptyState
          title={t('statements.empty.title')}
          body={t('statements.empty.body')}
          action={<EmptyAction kind="versions" />}
        />
      </div>
    );
  if (!data || !selection || !request)
    return (
      <div className="flex flex-col gap-6" data-testid="cd-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-64 w-full" />
        <Skeleton className="h-96 w-full" />
      </div>
    );

  const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
  const period = data.period ?? '—';
  return (
    <div className="flex flex-col gap-8" data-testid="cgnc-dashboard">
      {header}
      <StatementsToolbar
        selection={selection}
        versions={versions}
        periods={data.periods}
        period={data.period}
        compare={data.compare}
        onChange={setPicked}
        showTab={false}
        testPrefix="cd"
      />
      {data.periods.length === 0 ? (
        <EmptyState title={t('statements.noData.title')} body={t('statements.noData.body')} />
      ) : (
        <>
          <DashboardNotes view={data} />
          <IndicatorBand indicators={data.indicators} />
          <div className="grid grid-cols-1 gap-8 xl:grid-cols-2">
            <CascadeCard steps={data.cascade} period={period} currency={currency} />
            <StructureCard
              assets={data.assets}
              liabilities={data.liabilities}
              period={period}
              currency={currency}
            />
          </div>
          <ContributionCard
            rows={data.contributions}
            total={data.contributionTotal}
            period={period}
            currency={currency}
          />
          <EsgCard
            tfr={data.tfr}
            caf={data.caf}
            subtitle={t('statements.income.subtitle', {
              period,
              previous: data.compareIncomePeriod ?? '—',
              currency,
            })}
            onDrill={(f) => setTarget({ statement: 'INCOME', ...f })}
          />
        </>
      )}
      <StatementsDrill request={request} view={data} target={target} onClose={() => setTarget(null)} />
    </div>
  );
}
