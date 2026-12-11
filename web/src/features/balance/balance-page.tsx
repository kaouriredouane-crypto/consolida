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
import { BalanceSummary } from './balance-summary';
import { BalanceTable, type DrillTarget } from './balance-table';
import { BalanceToolbar, type BalanceSelection } from './balance-toolbar';
import { DrillPanel } from './drill-panel';
import { PairsTable } from './pairs-table';
import { useBalance } from './use-balance';
import { balancePage } from './balance-export';

/** Consolidated trial balance: entities, eliminations, group (v1.5.0). */
export function BalancePage() {
  const { t, tc, i18n } = useCodeT();
  const settings = useSettings();
  const versions = settings.data?.settings.versions ?? [];
  // Actuals carry the balance sheet: they come first.
  const first = versions.find((v) => v.kind === 'REALISE') ?? versions[0];
  const [picked, setPicked] = useState<BalanceSelection | null>(null);
  const selection: BalanceSelection | null =
    picked ?? (first ? { version: first.code, period: null, depth: 3 } : null);
  const request = selection
    ? { version: selection.version, period: selection.period, depth: selection.depth }
    : null;
  const view = useBalance(request);
  const [target, setTarget] = useState<DrillTarget | null>(null);
  const data = view.data;
  const unit = useFilters((s) => s.unit);
  const exportEntry = useMemo(() => {
    if (!data) return null;
    const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
    return { page: 'BALANCE' as const, build: () => balancePage(data, tc, currency, i18n.language === 'en') };
  }, [data, tc, unit, i18n.language]);
  useRegisterExport(exportEntry);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.steering'), t('nav.balance')]}
      title={t('balance.title')}
      subtitle={t('balance.subtitle')}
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
      <div className="flex flex-col gap-6" data-testid="bal-empty">
        {header}
        <EmptyState
          title={t('balance.empty.title')}
          body={t('balance.empty.body')}
          action={<EmptyAction kind="versions" />}
        />
      </div>
    );
  if (!data || !selection || !request)
    return (
      <div className="flex flex-col gap-6" data-testid="bal-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-96 w-full" />
      </div>
    );

  return (
    <div className="flex flex-col gap-6" data-testid="balance">
      {header}
      <BalanceToolbar
        selection={selection}
        versions={versions}
        periods={data.periods}
        period={data.period}
        onChange={setPicked}
      />
      {data.rows.length === 0 ? (
        <EmptyState title={t('balance.noData.title')} body={t('balance.noData.body')} />
      ) : (
        <>
          <BalanceSummary view={data} />
          <Card>
            <CardHeader
              title={t('balance.table.title')}
              subtitle={t('balance.table.subtitle', {
                currency: `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`,
              })}
            />
            <CardBody>
              <BalanceTable view={data} onDrill={setTarget} />
            </CardBody>
          </Card>
          <Card>
            <CardHeader title={t('balance.pairs.title')} subtitle={t('balance.pairs.subtitle')} />
            <CardBody>
              {data.pairs.length === 0 ? (
                <EmptyState title={t('balance.pairs.emptyTitle')} body={t('balance.pairs.emptyBody')} />
              ) : (
                <PairsTable view={data} />
              )}
            </CardBody>
          </Card>
        </>
      )}
      <DrillPanel request={request} target={target} onClose={() => setTarget(null)} />
    </div>
  );
}
