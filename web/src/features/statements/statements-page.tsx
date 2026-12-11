import { useMemo, useState } from 'react';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { EmptyAction } from '@/components/ui/empty-action';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { useSettings } from '@/features/settings/use-settings';
import { errorMessage } from '@/lib/errors';
import { ExportMenu } from '@/features/export/export-menu';
import { useRegisterExport } from '@/features/export/export-store';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { StatementTable, type StatementTarget } from './statement-table';
import { StatementsDrill } from './statements-drill';
import { StatementsSummary } from './statements-summary';
import { StatementsToolbar, type StatementsSelection } from './statements-toolbar';
import { useStatements } from './use-statements';
import { statementsPage } from './statements-export';

/** Consolidated CGNC statements N / N-1: balance sheet and CPC (v1.5.1). */
export function StatementsPage() {
  const { t, tc } = useCodeT();
  const settings = useSettings();
  const versions = settings.data?.settings.versions ?? [];
  // The latest actual: the comparative is the actual of the year before.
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
  const view = useStatements(request);
  const [target, setTarget] = useState<StatementTarget | null>(null);
  const data = view.data;
  const unit = useFilters((s) => s.unit);
  const exportEntry = useMemo(() => {
    if (!data) return null;
    const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
    return { page: 'STATEMENTS' as const, build: () => statementsPage(data, tc, currency) };
  }, [data, tc, unit]);
  useRegisterExport(exportEntry);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.steering'), t('nav.statements')]}
      title={t('statements.title')}
      subtitle={t('statements.subtitle')}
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
      <div className="flex flex-col gap-6" data-testid="st-empty">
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
      <div className="flex flex-col gap-6" data-testid="st-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-96 w-full" />
      </div>
    );

  const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
  const subtitle = (key: string, period: string | null) =>
    tc(key, { period: data.period ?? '—', previous: period ?? '—', currency });
  return (
    <div className="flex flex-col gap-6" data-testid="statements">
      {header}
      <StatementsToolbar
        selection={selection}
        versions={versions}
        periods={data.periods}
        period={data.period}
        compare={data.compare}
        onChange={setPicked}
      />
      {data.periods.length === 0 ? (
        <EmptyState title={t('statements.noData.title')} body={t('statements.noData.body')} />
      ) : (
        <>
          <StatementsSummary view={data} />
          {selection.tab === 'sheet' ? (
            <div className="grid grid-cols-1 gap-6 2xl:grid-cols-2">
              <Card>
                <CardHeader
                  title={t('statements.assets.title')}
                  subtitle={subtitle('statements.assets.subtitle', data.compareSheetPeriod)}
                />
                <CardBody>
                  <StatementTable
                    statement="ASSETS"
                    rows={data.assets}
                    caption={t('statements.assets.title')}
                    onDrill={setTarget}
                  />
                </CardBody>
              </Card>
              <Card>
                <CardHeader
                  title={t('statements.liabilities.title')}
                  subtitle={subtitle('statements.liabilities.subtitle', data.compareSheetPeriod)}
                />
                <CardBody>
                  <StatementTable
                    statement="LIABILITIES"
                    rows={data.liabilities}
                    caption={t('statements.liabilities.title')}
                    onDrill={setTarget}
                  />
                </CardBody>
              </Card>
            </div>
          ) : (
            <Card>
              <CardHeader
                title={t('statements.income.title')}
                subtitle={subtitle('statements.income.subtitle', data.compareIncomePeriod)}
              />
              <CardBody>
                <StatementTable
                  statement="INCOME"
                  rows={data.income}
                  caption={t('statements.income.title')}
                  onDrill={setTarget}
                />
              </CardBody>
            </Card>
          )}
        </>
      )}
      <StatementsDrill request={request} view={data} target={target} onClose={() => setTarget(null)} />
    </div>
  );
}
