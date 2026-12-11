import { AlertTriangle } from 'lucide-react';
import { useMemo, useState } from 'react';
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
import { AmountsCard, type TreasuryTarget } from './amounts-card';
import { EntitiesCard } from './entities-card';
import { TreasuryBand } from './treasury-band';
import { TreasuryDrill } from './treasury-drill';
import { TreasuryToolbar, type TreasurySelection } from './treasury-toolbar';
import { TrendCard } from './trend-card';
import { useTreasury } from './use-treasury';
import { treasuryPage } from './treasury-export';

/** Treasury indicators from the imported balances (v1.6.0). */
export function TreasuryPage() {
  const { t, tc } = useCodeT();
  const settings = useSettings();
  const versions = settings.data?.settings.versions ?? [];
  const actuals = versions.filter((v) => v.kind === 'REALISE');
  const first =
    actuals.reduce<(typeof versions)[number] | undefined>(
      (best, v) => (!best || v.fiscalYear > best.fiscalYear ? v : best),
      undefined,
    ) ?? versions[0];
  const [picked, setPicked] = useState<TreasurySelection | null>(null);
  const selection = picked ?? (first ? { version: first.code, period: null } : null);
  const view = useTreasury(selection);
  const [target, setTarget] = useState<TreasuryTarget | null>(null);
  const data = view.data;
  const unit = useFilters((s) => s.unit);
  const exportEntry = useMemo(() => {
    if (!data) return null;
    const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
    return { page: 'TREASURY' as const, build: () => treasuryPage(data, tc, currency) };
  }, [data, tc, unit]);
  useRegisterExport(exportEntry);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.steering'), t('nav.treasury')]}
      title={t('treasury.title')}
      subtitle={t('treasury.subtitle')}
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
      <div className="flex flex-col gap-6" data-testid="tr-empty">
        {header}
        <EmptyState
          title={t('statements.empty.title')}
          body={t('statements.empty.body')}
          action={<EmptyAction kind="versions" />}
        />
      </div>
    );
  if (!data || !selection)
    return (
      <div className="flex flex-col gap-6" data-testid="tr-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-40 w-full" />
        <Skeleton className="h-80 w-full" />
      </div>
    );

  const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
  const period = data.period ?? '—';
  return (
    <div className="flex flex-col gap-8" data-testid="treasury">
      {header}
      <TreasuryToolbar
        selection={selection}
        versions={versions}
        periods={data.periods}
        period={data.period}
        onChange={setPicked}
      />
      {data.periods.length === 0 ? (
        <EmptyState title={t('statements.noData.title')} body={t('statements.noData.body')} />
      ) : (
        <>
          <div
            className="flex flex-col gap-2 rounded-md border border-border bg-surface px-4 py-3"
            data-testid="tr-summary"
          >
            <p className="text-caption text-text-2">
              {t('treasury.summary', {
                start: data.startPeriod ?? '—',
                period,
                days: String(data.days),
              })}
            </p>
            {data.warnings.length > 0 ? (
              <ul className="flex flex-col gap-1" data-testid="tr-warnings">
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
          </div>
          <TreasuryBand indicators={data.indicators} />
          <TrendCard series={data.series} currency={currency} />
          <EntitiesCard
            entities={data.entities}
            period={period}
            currency={currency}
            canEdit={data.canEdit}
            onDrill={setTarget}
          />
          <div className="max-w-3xl">
            <AmountsCard
              amounts={data.amounts}
              period={period}
              start={data.startPeriod ?? '—'}
              days={data.days}
              currency={currency}
              onDrill={setTarget}
            />
          </div>
        </>
      )}
      <TreasuryDrill
        request={selection}
        version={data.version}
        period={period}
        target={target}
        onClose={() => setTarget(null)}
      />
    </div>
  );
}
