import { useRouter, useRouterState } from '@tanstack/react-router';
import { useEffect, useState } from 'react';
import type { SavedView } from '@/backend/generated/SavedView';
import type { ViewSpec } from '@/backend/generated/ViewSpec';
import { ChartFrame } from '@/components/ui/chart-frame';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import type { DashboardContext } from '@/features/dashboard/dashboard-gate';
import { DashboardPage } from '@/features/dashboard/dashboard-page';
import { useSourceText } from '@/features/dashboard/source-note';
import { useSavedViews, useViewReport } from '@/features/dashboard/use-analytics';
import { useRegisterExport } from '@/features/export/export-store';
import { useExportKit } from '@/features/export/kit';
import { viewsPage } from '@/features/export/pages/views';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useIsMobile } from '@/lib/use-media';
import { fromSearch, useFilters } from '@/stores/filters';
import { useViewLabels } from './labels';
import { SavedViews } from './saved-views';
import { DEFAULT_SPEC } from './spec';
import { CHART_ROWS, ViewChart } from './view-chart';
import { ViewBuilder } from './view-builder';
import { ViewTable } from './view-table';

/** The saved view open, kept in the address (`v=V0001`). */
function useViewParam(initial: string | null): [string | null, (id: string | null) => void] {
  const router = useRouter();
  const [id, setId] = useState<string | null>(initial);
  const set = (next: string | null) => {
    setId(next);
    const search = { ...(router.state.location.search as Record<string, unknown>) };
    if (next) search.v = next;
    else delete search.v;
    void router.navigate({ to: '/views', search: search as never, replace: true });
  };
  return [id, set];
}

function ViewsView({ ctx }: { ctx: DashboardContext }) {
  const raw = useRouterState({
    select: (st) => {
      const v = (st.location.search as Record<string, unknown>).v;
      return typeof v === 'string' ? v : null;
    },
  });
  const saved = useSavedViews();
  if (!saved.data) return <Skeleton className="h-96 w-full" />;
  const linked = saved.data.find((v) => v.id === raw) ?? null;
  // A new saved view in the address (palette, list) opens it afresh.
  return <ViewsBody key={linked?.id ?? '-'} ctx={ctx} linked={linked} />;
}

/** `linked`: the saved view of the address, opened on arrival. */
function ViewsBody({ ctx, linked }: { ctx: DashboardContext; linked: SavedView | null }) {
  const { t } = useCodeT();
  const { unit } = useFilters();
  const compact = useIsMobile();
  const [spec, setSpec] = useState<ViewSpec>(linked?.spec ?? DEFAULT_SPEC);
  const [current, setCurrent] = useViewParam(linked?.id ?? null);
  const query = useViewReport(ctx.request, spec);
  const data = query.data;
  const fmt = useViewLabels(ctx.view, ctx.labels, unit);
  const source = useSourceText(data?.sources, ctx.labels.version);
  const savedViews = useSavedViews().data;
  const kit = useExportKit(ctx);
  const viewName = savedViews?.find((v) => v.id === current)?.name ?? null;
  useRegisterExport(
    data && data.rows.length > 0
      ? { page: 'VIEWS', build: () => viewsPage(data, kit, fmt, viewName, source) }
      : null,
  );

  const open = (v: SavedView) => {
    setSpec(v.spec);
    setCurrent(v.id);
    useFilters.setState(fromSearch(v.filters));
  };
  // The filters of a linked view apply once, on arrival.
  const [arrival] = useState(linked);
  useEffect(() => {
    if (arrival) useFilters.setState(fromSearch(arrival.filters));
  }, [arrival]);

  const names = data
    ? { reference: ctx.labels.version(data.reference), compare: ctx.labels.version(data.compare) }
    : { reference: '', compare: '' };
  const chartClass = compact ? 'h-72' : 'h-96';
  return (
    <div className="grid gap-6 xl:grid-cols-[minmax(0,1fr)_18rem]">
      <div className="flex min-w-0 flex-col gap-6">
        <ViewBuilder view={ctx.view} labels={ctx.labels} spec={spec} onChange={setSpec} />
        {query.isError ? (
          <ErrorState onRetry={() => void query.refetch()} message={errorMessage(t, query.error)} />
        ) : !data ? (
          <Skeleton className="h-96 w-full" />
        ) : data.rows.length === 0 ? (
          <div className="rounded-md border border-border bg-surface shadow-card" data-testid="views-empty">
            <EmptyState title={t('views.empty')} body={t('lines.emptyBody')} />
          </div>
        ) : (
          <>
            {data.spec.visual !== 'TABLE' ? (
              <ChartFrame
                titleId="views-chart-title"
                figure={t('common.figure', { n: 1 })}
                title={t(`views.visuals.${data.spec.visual}`)}
                subtitle={
                  data.rows.length > CHART_ROWS
                    ? t('views.chartRows', { count: CHART_ROWS })
                    : data.spec.rows.map(fmt.dimTitle).join(' · ')
                }
                source={source}
              >
                <ViewChart result={data} names={names} fmt={fmt} unit={unit} className={chartClass} />
              </ChartFrame>
            ) : null}
            <ViewTable result={data} names={names} fmt={fmt} />
            {data.truncated ? (
              <p className="text-small text-warning" data-testid="views-truncated">
                {t('views.truncated')}
              </p>
            ) : null}
          </>
        )}
        <p className="text-caption text-text-3" data-testid="views-source">
          {source}
        </p>
      </div>
      <SavedViews
        spec={spec}
        current={current}
        onOpen={open}
        onSaved={(v) => setCurrent(v.id)}
        onDeleted={(id) => (id === current ? setCurrent(null) : undefined)}
      />
    </div>
  );
}

/** D11 — View builder with saved views (PRD EX-D11). */
export function ViewsPage() {
  const { t } = useCodeT();
  return (
    <DashboardPage
      group="steering"
      nav="views"
      title={t('views.title')}
      measure={t('views.measure')}
      testId="views-page"
    >
      {(ctx) => <ViewsView ctx={ctx} />}
    </DashboardPage>
  );
}
