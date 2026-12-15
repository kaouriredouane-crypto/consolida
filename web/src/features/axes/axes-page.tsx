import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import type { AxisRow } from '@/backend/generated/AxisRow';
import { BarChart } from '@/components/charts/bar-chart';
import { ScatterChart } from '@/components/charts/scatter-chart';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { Select } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import type { DashboardContext } from '@/features/dashboard/dashboard-gate';
import { DashboardPage } from '@/features/dashboard/dashboard-page';
import { EditableHeadline, useHeadlineText } from '@/features/dashboard/headline';
import { anchorOf, SourceDrill, type SourceTarget } from '@/features/dashboard/source-drill';
import { useSourceText } from '@/features/dashboard/source-note';
import { useAxisReport } from '@/features/dashboard/use-analytics';
import { titleKey } from '@/features/dashboard/use-dashboard';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useIsMobile } from '@/lib/use-media';
import { useFilters } from '@/stores/filters';
import { useRegisterExport } from '@/features/export/export-store';
import { useExportKit } from '@/features/export/kit';
import { axesPage } from '@/features/export/pages/axes';
import { AxisTable } from './axis-table';

function AxesView({ ctx }: { ctx: DashboardContext }) {
  const { t } = useCodeT();
  const { unit } = useFilters();
  const compact = useIsMobile();
  const [axis, setAxis] = useState<string | null>(null);
  const [drill, setDrill] = useState<SourceTarget | null>(null);
  const query = useAxisReport(ctx.request, axis);
  const data = query.data;
  const headlineText = useHeadlineText(ctx.labels);
  const source = useSourceText(data?.sources, ctx.labels.version);
  const labelOf = (r: AxisRow) => r.label || t('axes.unassigned');
  const kit = useExportKit(ctx);
  useRegisterExport(
    data
      ? { page: 'AXES', build: () => axesPage(data, kit, titleKey(`axes-${data.axis}`, ctx.request), source) }
      : null,
  );

  const open = (r: AxisRow) => {
    const q = ctx.request;
    const query = (version: string) => ({
      query: {
        perimeter: { kind: 'BUS' as const, codes: r.bus },
        from: q.from,
        to: q.to,
        versions: [version],
        mode: q.mode,
        allocation: q.allocation,
        dims: [{ kind: 'FAMILY' as const }],
        alignTo: anchorOf(q),
      },
      version,
      key: ['REVENUE'],
    });
    setDrill({
      label: `${ctx.labels.family('REVENUE')} · ${labelOf(r)}`,
      sources: [query(q.compare), query(q.reference)],
    });
  };

  if (query.isError) return <ErrorState onRetry={() => void query.refetch()} />;
  if (!data) {
    return (
      <div className="flex flex-col gap-4" data-testid="axes-loading">
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-80 w-full" />
      </div>
    );
  }
  if (!data.axis) {
    return (
      <div className="rounded-md border border-border bg-surface shadow-card" data-testid="axes-none">
        <EmptyState
          title={t('axes.noneTitle')}
          body={t('axes.noneBody')}
          action={
            <Button asChild variant="secondary">
              <Link to="/settings/axes">{t('axes.configure')}</Link>
            </Button>
          }
        />
      </div>
    );
  }
  const valued = data.rows.filter((r) => r.value !== '');
  const withMargin = [...valued].filter((r) => r.compare.marginBps !== null);
  withMargin.sort((a, b) => (b.compare.marginBps ?? 0) - (a.compare.marginBps ?? 0));
  return (
    <>
      {data.axes.length > 1 ? (
        <label className="flex items-center gap-2 text-small text-text-2">
          {t('axes.axis')}
          <Select
            value={data.axis}
            onChange={(e) => setAxis(e.target.value)}
            className="w-auto min-w-48"
            data-testid="axes-select"
          >
            {data.axes.map(([code, name]) => (
              <option key={code} value={code}>
                {name}
              </option>
            ))}
          </Select>
        </label>
      ) : null}
      <EditableHeadline
        generated={headlineText(data.headline)}
        titleKey={titleKey(`axes-${data.axis}`, ctx.request)}
        testId="axes-headline"
      />
      <div className="grid gap-6 lg:grid-cols-2">
        <ChartFrame
          titleId="axes-margin-title"
          figure={t('common.figure', { n: 1 })}
          title={t('axes.marginTitle', { axis: data.axisName ?? '' })}
          subtitle={t('axes.marginSubtitle')}
          source={source}
        >
          <div data-testid="axes-bars">
            <BarChart
              categories={withMargin.map(labelOf)}
              series={[
                { name: data.compare, values: withMargin.map((r) => r.compare.marginBps ?? 0), color: 0 },
                {
                  name: data.reference,
                  values: withMargin.map((r) => r.reference.marginBps ?? 0),
                  color: 'muted',
                },
              ]}
              format={(v) => formatBps(v)}
              label={t('axes.marginTitle', { axis: data.axisName ?? '' })}
              horizontal
              showLegend
              className={compact ? 'h-64' : 'h-80'}
            />
          </div>
        </ChartFrame>
        <ChartFrame
          titleId="axes-scatter-title"
          figure={t('common.figure', { n: 2 })}
          title={t('axes.scatterTitle')}
          subtitle={t('axes.scatterSubtitle')}
          source={source}
        >
          <div data-testid="axes-scatter">
            <ScatterChart
              points={withMargin.map((r) => ({
                label: labelOf(r),
                x: r.compare.revenue,
                y: r.compare.marginBps ?? 0,
                partial: r.partial,
              }))}
              xName={ctx.labels.family('REVENUE')}
              yName={t('axes.margin')}
              unit={unit}
              label={t('axes.scatterTitle')}
              className={compact ? 'h-64' : 'h-80'}
            />
          </div>
        </ChartFrame>
      </div>
      <AxisTable report={data} labelOf={labelOf} labels={ctx.labels} unit={unit} onOpen={open} />
      <p className="text-caption text-text-3" data-testid="axes-source">
        {source}
      </p>
      <SourceDrill target={drill} labels={ctx.labels} unit={unit} onClose={() => setDrill(null)} />
    </>
  );
}

/** D06 — Transverse axes (PRD EX-D06). */
export function AxesPage() {
  const { t } = useCodeT();
  return (
    <DashboardPage
      group="steering"
      nav="axes"
      title={t('axes.title')}
      measure={t('axes.measure')}
      testId="axes-page"
    >
      {(ctx) => <AxesView ctx={ctx} />}
    </DashboardPage>
  );
}
