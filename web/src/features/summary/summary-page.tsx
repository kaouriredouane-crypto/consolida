import { Link } from '@tanstack/react-router';
import { ArrowRight, Presentation } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { useComments } from '@/features/comments/use-comments';
import { useWarningText } from '@/features/consolidation/coverage-panel';
import { DashboardGate, type DashboardContext } from '@/features/dashboard/dashboard-gate';
import { DrillNavigator, type DrillTarget } from '@/features/dashboard/drill-navigator';
import { useFilterTexts } from '@/features/dashboard/filter-fields';
import { EditableHeadline, useHeadlineText } from '@/features/dashboard/headline';
import { useSourceText } from '@/features/dashboard/source-note';
import { titleKey, usePnlStatement, useSummaryReport } from '@/features/dashboard/use-dashboard';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { ExportMenu } from '@/features/export/export-menu';
import { ShareMenu } from '@/features/share/share-menu';
import { useRegisterExport } from '@/features/export/export-store';
import { useExportKit } from '@/features/export/kit';
import { summaryPage } from '@/features/export/pages/summary';
import { Presenter } from './presenter';
import { PresenterCover } from './presenter-cover';
import { StickyBand } from './sticky-band';
import { summarySections } from './summary-sections';
import { SummarySkeleton } from './skeleton';

/** Drill-down of the summary: it reads the statement once a figure is opened. */
function SummaryDrill({
  ctx,
  target,
  onClose,
}: {
  ctx: DashboardContext;
  target: DrillTarget | null;
  onClose: () => void;
}) {
  const { unit } = useFilters();
  const statement = usePnlStatement(target ? ctx.request : null);
  const data = statement.data;
  if (!data || !target) return null;
  // A line absent from the statement (no amount) falls back to the net result.
  const rowId = data.rows.some((r) => r.id === target.rowId) ? target.rowId : 'S:NET_RESULT';
  const prior =
    data.prior && data.priorFrom && data.priorTo
      ? { version: data.prior, from: data.priorFrom, to: data.priorTo }
      : null;
  return (
    <DrillNavigator
      target={{ ...target, rowId }}
      rows={data.rows}
      request={ctx.request}
      prior={prior}
      labels={ctx.labels}
      unit={unit}
      onClose={onClose}
    />
  );
}

function SummaryView({ ctx }: { ctx: DashboardContext }) {
  const { t } = useCodeT();
  const { unit, mode } = useFilters();
  const { request, labels } = ctx;
  const report = useSummaryReport(request);
  const comments = useComments(request.compare);
  const data = report.data;
  const headlineText = useHeadlineText(labels);
  const texts = useFilterTexts(ctx.view, ctx.structure, ctx.resolved);
  const source = useSourceText(data?.sources, labels.version);
  const warningText = useWarningText();
  const [target, setTarget] = useState<DrillTarget | null>(null);
  const [headlineEl, setHeadlineEl] = useState<HTMLDivElement | null>(null);
  const [presenting, setPresenting] = useState(false);
  const kit = useExportKit(ctx);
  useRegisterExport(
    data
      ? { page: 'SUMMARY', build: () => summaryPage(data, kit, titleKey('summary', request), source) }
      : null,
  );
  const modeLabel = (
    mode === 'consolidated' ? t('filters.consolidated') : t('filters.aggregated')
  ).toLowerCase();
  const scope = (measure: string, u: string = t(`units.${unit}`)) =>
    t('common.scopeLine', {
      measure,
      unit: u,
      period: texts.months,
      scope: texts.perimeter,
      mode: modeLabel,
    });

  const sections = data
    ? summarySections({
        data,
        labels,
        settings: ctx.view.settings,
        comments: comments.data ?? [],
        unit,
        source,
        t,
        scope,
        onTarget: setTarget,
      })
    : null;

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-8">
      <PageHeader
        breadcrumb={[t('nav.groups.steering'), t('nav.home')]}
        title={t('summary.title')}
        subtitle={`${texts.perimeter} · ${modeLabel} · ${texts.period} · ${texts.versions}`}
        actions={
          <>
            {data ? (
              <Button variant="secondary" onClick={() => setPresenting(true)} data-testid="present">
                <Presentation aria-hidden="true" />
                {t('summary.present.button')}
              </Button>
            ) : null}
            <ShareMenu />
            <ExportMenu />
            <Button variant="secondary" asChild>
              <Link to="/pnl" search={(s) => s}>
                {t('summary.openPnl')}
                <ArrowRight className="rtl:-scale-x-100" aria-hidden="true" />
              </Link>
            </Button>
          </>
        }
      />
      {report.isError ? (
        <ErrorState onRetry={() => void report.refetch()} />
      ) : !data ? (
        <SummarySkeleton bare />
      ) : data.kpis.every((k) => k.reference === null && k.compare === null) ? (
        <div className="rounded-md border border-border bg-surface shadow-card">
          <EmptyState title={t('dashboard.empty.noDataTitle')} body={t('dashboard.empty.noDataBody')} />
        </div>
      ) : (
        <>
          <div ref={setHeadlineEl}>
            <EditableHeadline
              generated={headlineText(data.headline)}
              titleKey={titleKey('summary', request)}
              testId="headline"
            />
          </div>
          <StickyBand
            watch={headlineEl}
            headline={headlineText(data.headline)}
            kpi={data.kpis.find((k) => k.code === 'NET_RESULT')}
            versions={texts.versions}
          />
          {data.warnings.map((w, i) => (
            <p
              key={i}
              role="status"
              className="rounded-md bg-warning/10 px-3 py-2 text-small text-warning-text"
            >
              {warningText(w)}
            </p>
          ))}
          {sections?.kpis}
          {sections?.bridge}
          {sections?.flows}
          {sections?.top}
          {presenting ? (
            <Presenter
              onClose={() => setPresenting(false)}
              slides={[
                {
                  key: 'cover',
                  content: (
                    <PresenterCover
                      period={texts.period}
                      headline={headlineText(data.headline)}
                      kpi={data.kpis.find((k) => k.code === 'NET_RESULT')}
                      versions={texts.versions}
                    />
                  ),
                },
                { key: 'kpis', content: sections?.kpis },
                { key: 'bridge', content: sections?.bridge },
                { key: 'flows', content: sections?.flows },
                { key: 'top', content: sections?.top },
              ]}
            />
          ) : null}
          <SummaryDrill ctx={ctx} target={target} onClose={() => setTarget(null)} />
        </>
      )}
    </div>
  );
}

/** D01 — Executive summary (DESIGN §7, screen 1; mobile screen 6). */
export function SummaryPage() {
  const { t } = useCodeT();
  return (
    <DashboardGate
      skeleton={<SummarySkeleton />}
      header={
        <PageHeader
          breadcrumb={[t('nav.groups.steering'), t('nav.home')]}
          title={t('summary.title')}
          subtitle={t('dashboard.empty.subtitle')}
        />
      }
    >
      {(ctx) => <SummaryView ctx={ctx} />}
    </DashboardGate>
  );
}
