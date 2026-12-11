import { AlertTriangle } from 'lucide-react';
import { useMemo, useState } from 'react';
import type { TreasuryPlanRequest } from '@/backend/generated/TreasuryPlanRequest';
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
import { DelaysCard } from './delays-card';
import { FlowsCard } from './flows-card';
import { PlanBand } from './plan-band';
import { PlanChart } from './plan-chart';
import { PlanTable } from './plan-table';
import { PlanToolbar } from './plan-toolbar';
import { useTreasuryPlan } from './use-treasury-plan';
import { treasuryPlanPage } from './plan-export';

/** Cash plan from the balance and the forecast (v1.6.1). */
export function TreasuryPlanPage() {
  const { t, tc } = useCodeT();
  const settings = useSettings();
  const versions = settings.data?.settings.versions ?? [];
  const actuals = versions.filter((v) => v.kind === 'REALISE');
  const first = actuals.reduce<(typeof versions)[number] | undefined>(
    (best, v) => (!best || v.fiscalYear > best.fiscalYear ? v : best),
    undefined,
  );
  const [picked, setPicked] = useState<TreasuryPlanRequest | null>(null);
  const request: TreasuryPlanRequest | null =
    picked ??
    (first ? { version: first.code, period: null, source: null, horizon: 'MONTHS12', entity: null } : null);
  const view = useTreasuryPlan(request);
  const data = view.data;
  const unit = useFilters((s) => s.unit);
  const exportEntry = useMemo(() => {
    if (!data) return null;
    const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
    return { page: 'TREASURY_PLAN' as const, build: () => treasuryPlanPage(data, tc, currency) };
  }, [data, tc, unit]);
  useRegisterExport(exportEntry);

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.steering'), t('nav.treasuryPlan')]}
      title={t('treasuryPlan.title')}
      subtitle={t('treasuryPlan.subtitle')}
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
      <div className="flex flex-col gap-6" data-testid="tp-empty">
        {header}
        <EmptyState
          title={t('treasuryPlan.empty.title')}
          body={t('treasuryPlan.empty.body')}
          action={<EmptyAction kind="import" />}
        />
      </div>
    );
  if (!data || !request)
    return (
      <div className="flex flex-col gap-6" data-testid="tp-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-40 w-full" />
        <Skeleton className="h-80 w-full" />
      </div>
    );

  const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
  const selected = data.entities.find((e) => e.entity === data.entity);
  return (
    <div className="flex flex-col gap-8" data-testid="treasury-plan">
      {header}
      <PlanToolbar
        request={request}
        actuals={actuals}
        periods={data.periods}
        period={data.period}
        sources={data.sources}
        entities={data.entities}
        onChange={setPicked}
      />
      {data.periods.length === 0 ? (
        <EmptyState title={t('statements.noData.title')} body={t('statements.noData.body')} />
      ) : (
        <>
          <div
            className="flex flex-col gap-2 rounded-md border border-border bg-surface px-4 py-3"
            data-testid="tp-summary"
          >
            <p className="text-caption text-text-2">
              {t(data.entity ? 'treasuryPlan.summaryEntity' : 'treasuryPlan.summary', {
                period: data.period ?? '—',
                sources: data.sourcesUsed.join(', ') || '—',
              })}
            </p>
            {data.warnings.length > 0 ? (
              <ul className="flex flex-col gap-1" data-testid="tp-warnings">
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
          <PlanBand view={data} />
          <PlanChart view={data} currency={currency} />
          <PlanTable view={data} currency={currency} />
          <DelaysCard entities={data.entities} />
          {selected ? (
            <FlowsCard
              key={`${selected.entity}-${data.months.join()}`}
              entity={selected.entity}
              name={selected.name}
              months={data.months}
              flows={data.flows}
              currency={data.currency}
              canEdit={selected.canEdit}
            />
          ) : (
            <p className="text-small text-text-3" data-testid="tp-flows-hint">
              {t('treasuryPlan.flows.hint')}
            </p>
          )}
        </>
      )}
    </div>
  );
}
