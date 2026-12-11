import { useCallback, useState } from 'react';
import type { BridgeReport } from '@/backend/generated/BridgeReport';
import type { BridgeStep } from '@/backend/generated/BridgeStep';
import type { BridgeTarget } from '@/backend/generated/BridgeTarget';
import { WaterfallChart } from '@/components/charts/waterfall-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import type { DashboardContext } from '@/features/dashboard/dashboard-gate';
import { DashboardPage } from '@/features/dashboard/dashboard-page';
import { EditableHeadline, useHeadlineText } from '@/features/dashboard/headline';
import { drillOf, SourceDrill, type SourceTarget } from '@/features/dashboard/source-drill';
import { useSourceText } from '@/features/dashboard/source-note';
import { useBridgeReport } from '@/features/dashboard/use-analytics';
import { titleKey } from '@/features/dashboard/use-dashboard';
import { useCodeT } from '@/lib/i18n-helpers';
import { useIsMobile } from '@/lib/use-media';
import { useRegisterExport } from '@/features/export/export-store';
import { useExportKit } from '@/features/export/kit';
import { bridgePage } from '@/features/export/pages/bridge';
import { useFilters } from '@/stores/filters';
import { StepTable } from './step-table';
import { VpmTable } from './vpm-table';

type View = 'line' | 'entity' | 'effect';

/** Label of a step of the cascade. */
function useStepLabel(report: BridgeReport | undefined, ctx: DashboardContext, view: View) {
  const { t, tc } = useCodeT();
  return useCallback(
    (code: string) => {
      if (code === 'REFERENCE') return report?.reference ?? code;
      if (code === 'COMPARE')
        return report?.target === 'LANDING' ? t('bridge.landing') : (report?.compare ?? code);
      if (code === 'OTHERS') return t('steps.OTHERS');
      if (view === 'effect') return tc(`bridge.effects.${code}`);
      return view === 'entity' ? ctx.labels.entity(code) : ctx.labels.family(code);
    },
    [t, tc, view, ctx.labels, report?.reference, report?.compare, report?.target],
  );
}

function BridgeView({ ctx }: { ctx: DashboardContext }) {
  const { t } = useCodeT();
  const { unit } = useFilters();
  const compact = useIsMobile();
  const [target, setTarget] = useState<BridgeTarget>('COMPARE');
  const [view, setView] = useState<View>('line');
  const [drill, setDrill] = useState<SourceTarget | null>(null);
  const query = useBridgeReport(ctx.request, target);
  const data = query.data;
  const headlineText = useHeadlineText(ctx.labels);
  const source = useSourceText(data?.sources, ctx.labels.version);
  const shown: View = view === 'effect' && data && data.byEffect.length === 0 ? 'line' : view;
  const labelOf = useStepLabel(data, ctx, shown);
  const kit = useExportKit(ctx);
  useRegisterExport(
    data
      ? {
          page: 'BRIDGE',
          build: () => bridgePage(data, kit, titleKey(`bridge-${target}`, ctx.request), source),
        }
      : null,
  );
  const steps: BridgeStep[] = !data
    ? []
    : shown === 'line'
      ? data.byLine
      : shown === 'entity'
        ? data.byEntity
        : data.byEffect;

  const open = (step: BridgeStep) => {
    if (!data || step.kind !== 'DELTA' || shown === 'effect' || step.code === 'OTHERS') return;
    const dims = shown === 'entity' ? [{ kind: 'ENTITY' as const }] : [{ kind: 'FAMILY' as const }];
    const r = ctx.request;
    setDrill({
      label: labelOf(step.code),
      note: data.target === 'LANDING' ? t('bridge.landingNote') : undefined,
      sources: [
        drillOf(r, data.compare, { from: data.compareFrom, to: data.compareTo }, dims, [step.code]),
        drillOf(r, data.reference, { from: data.referenceFrom, to: data.referenceTo }, dims, [step.code]),
      ],
    });
  };

  const views = [
    { value: 'line' as const, label: t('summary.byFamily') },
    { value: 'entity' as const, label: t('summary.byEntity') },
    ...(data && data.byEffect.length > 0 ? [{ value: 'effect' as const, label: t('bridge.byEffect') }] : []),
  ];
  const chartTitle =
    data?.target === 'LANDING'
      ? t('bridge.chartLanding', { reference: ctx.request.reference })
      : t('summary.waterfallTitleVersions', {
          reference: ctx.request.reference,
          compare: ctx.request.compare,
        });

  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        <SegmentedControl<BridgeTarget>
          label={t('bridge.target')}
          value={target}
          onChange={setTarget}
          testId="bridge-target"
          options={[
            { value: 'COMPARE', label: ctx.request.compare },
            { value: 'LANDING', label: t('bridge.landing') },
          ]}
        />
        <SegmentedControl<View>
          label={t('bridge.view')}
          value={shown}
          onChange={setView}
          testId="bridge-view"
          options={views}
        />
      </div>
      {query.isError ? (
        <ErrorState onRetry={() => void query.refetch()} />
      ) : !data ? (
        <div className="flex flex-col gap-4" data-testid="bridge-loading">
          <Skeleton className="h-16 w-full" />
          <Skeleton className="h-80 w-full" />
        </div>
      ) : data.start === 0 && data.end === 0 ? (
        <div className="rounded-md border border-border bg-surface shadow-card">
          <EmptyState title={t('dashboard.empty.noDataTitle')} body={t('dashboard.empty.noDataBody')} />
        </div>
      ) : (
        <>
          <EditableHeadline
            generated={headlineText(data.headline)}
            titleKey={titleKey(`bridge-${target}`, ctx.request)}
            testId="bridge-headline"
          />
          <ChartFrame
            titleId="bridge-title"
            figure={t('common.figure', { n: 1 })}
            title={chartTitle}
            subtitle={
              data.target === 'LANDING' && data.lastActual
                ? t('bridge.landingSubtitle', { last: data.lastActual })
                : t('bridge.subtitle')
            }
            source={source}
          >
            <div data-testid="bridge-chart">
              <WaterfallChart
                steps={steps}
                labelOf={labelOf}
                label={chartTitle}
                compact={compact}
                className={compact ? 'h-64' : 'h-96'}
                onSelect={(i) => {
                  const s = steps[i];
                  if (s) open(s);
                }}
              />
            </div>
          </ChartFrame>
          <StepTable
            steps={steps}
            labelOf={labelOf}
            unit={unit}
            drillable={shown !== 'effect'}
            onOpen={open}
          />
          {shown === 'effect' ? <VpmTable rows={data.vpm} labels={ctx.labels} unit={unit} /> : null}
          <p className="text-caption text-text-3" data-testid="bridge-source">
            {source}
          </p>
          <SourceDrill target={drill} labels={ctx.labels} unit={unit} onClose={() => setDrill(null)} />
        </>
      )}
    </>
  );
}

/** D03 — Variance cascade (PRD EX-D03). */
export function BridgePage() {
  const { t } = useCodeT();
  return (
    <DashboardPage
      group="steering"
      nav="bridge"
      title={t('bridge.title')}
      measure={t('bridge.measure')}
      testId="bridge-page"
    >
      {(ctx) => <BridgeView ctx={ctx} />}
    </DashboardPage>
  );
}
