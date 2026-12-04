import { useState } from 'react';
import type { HeatmapRows } from '@/backend/generated/HeatmapRows';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import type { DashboardContext } from '@/features/dashboard/dashboard-gate';
import { DashboardPage } from '@/features/dashboard/dashboard-page';
import { EditableHeadline, useHeadlineText } from '@/features/dashboard/headline';
import { drillOf, SourceDrill, type SourceTarget } from '@/features/dashboard/source-drill';
import { useSourceText } from '@/features/dashboard/source-note';
import { useHeatmapReport } from '@/features/dashboard/use-analytics';
import { titleKey } from '@/features/dashboard/use-dashboard';
import { useCodeT } from '@/lib/i18n-helpers';
import { useRegisterExport } from '@/features/export/export-store';
import { useExportKit } from '@/features/export/kit';
import { heatmapPage } from '@/features/export/pages/heatmap';
import { useFilters } from '@/stores/filters';
import { HeatTable } from './heat-table';

function Legend() {
  const { t } = useCodeT();
  const items = [
    { className: 'bg-negative/30', label: t('heatmap.legend.unfavorable2') },
    { className: 'bg-negative/14', label: t('heatmap.legend.unfavorable') },
    { className: 'border border-border bg-surface', label: t('heatmap.legend.neutral') },
    { className: 'bg-positive/14', label: t('heatmap.legend.favorable') },
    { className: 'bg-positive/30', label: t('heatmap.legend.favorable2') },
  ];
  return (
    <ul
      className="flex flex-wrap gap-x-4 gap-y-2 text-caption text-text-2"
      aria-label={t('heatmap.legend.title')}
    >
      {items.map((i) => (
        <li key={i.label} className="flex items-center gap-1.5">
          <span className={`size-3 rounded-[3px] ${i.className}`} aria-hidden="true" />
          {i.label}
        </li>
      ))}
    </ul>
  );
}

function HeatmapView({ ctx }: { ctx: DashboardContext }) {
  const { t } = useCodeT();
  const { unit } = useFilters();
  const [rows, setRows] = useState<HeatmapRows>('ENTITY');
  const [drill, setDrill] = useState<SourceTarget | null>(null);
  const query = useHeatmapReport(ctx.request, rows);
  const data = query.data;
  const headlineText = useHeadlineText(ctx.labels);
  const source = useSourceText(data?.sources, ctx.labels.version);
  const rowLabel = rows === 'BU' ? ctx.labels.bu : ctx.labels.entity;
  const kit = useExportKit(ctx);
  useRegisterExport(
    data
      ? {
          page: 'HEATMAP',
          build: () => heatmapPage(data, kit, titleKey(`heatmap-${rows}`, ctx.request), source),
        }
      : null,
  );

  const open = (row: string, column: string) => {
    const r = ctx.request;
    const dims = [
      { kind: 'FAMILY' as const },
      rows === 'BU' ? { kind: 'BU' as const } : { kind: 'ENTITY' as const },
    ];
    const range = { from: r.from, to: r.to };
    setDrill({
      label: `${ctx.labels.family(column)} · ${rowLabel(row)}`,
      sources: [
        drillOf(r, r.compare, range, dims, [column, row]),
        drillOf(r, r.reference, range, dims, [column, row]),
      ],
    });
  };

  return (
    <>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <SegmentedControl<HeatmapRows>
          label={t('heatmap.rows')}
          value={rows}
          onChange={setRows}
          testId="heat-rows"
          options={[
            { value: 'ENTITY', label: t('summary.byEntity') },
            { value: 'BU', label: t('heatmap.byBu') },
          ]}
        />
        <Legend />
      </div>
      {query.isError ? (
        <ErrorState onRetry={() => void query.refetch()} />
      ) : !data ? (
        <div className="flex flex-col gap-4" data-testid="heatmap-loading">
          <Skeleton className="h-16 w-full" />
          <Skeleton className="h-96 w-full" />
        </div>
      ) : data.rows.length === 0 ? (
        <div className="rounded-md border border-border bg-surface shadow-card">
          <EmptyState title={t('dashboard.empty.noDataTitle')} body={t('dashboard.empty.noDataBody')} />
        </div>
      ) : (
        <>
          <EditableHeadline
            generated={headlineText(data.headline)}
            titleKey={titleKey(`heatmap-${rows}`, ctx.request)}
            testId="heatmap-headline"
          />
          <p className="text-small text-text-2">
            {t('heatmap.hint', { reference: data.reference, compare: data.compare })}
          </p>
          <HeatTable
            report={data}
            rowLabel={rowLabel}
            columnLabel={ctx.labels.family}
            unit={unit}
            onOpen={open}
          />
          <p className="text-caption text-text-3" data-testid="heatmap-source">
            {source}
          </p>
          <SourceDrill target={drill} labels={ctx.labels} unit={unit} onClose={() => setDrill(null)} />
        </>
      )}
    </>
  );
}

/** D04 — Heat map of the variances (PRD EX-D04). */
export function HeatmapPage() {
  const { t } = useCodeT();
  return (
    <DashboardPage
      group="steering"
      nav="heatmap"
      title={t('heatmap.title')}
      measure={t('heatmap.measure')}
      testId="heatmap-page"
    >
      {(ctx) => <HeatmapView ctx={ctx} />}
    </DashboardPage>
  );
}
