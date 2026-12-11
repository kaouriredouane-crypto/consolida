import { useRouter, useRouterState } from '@tanstack/react-router';
import { useState } from 'react';
import type { Dim } from '@/backend/generated/Dim';
import type { LineReport } from '@/backend/generated/LineReport';
import type { LineRow } from '@/backend/generated/LineRow';
import { TrendChart } from '@/components/charts/trend-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import type { DashboardContext } from '@/features/dashboard/dashboard-gate';
import { DashboardPage } from '@/features/dashboard/dashboard-page';
import { EditableHeadline, useHeadlineText } from '@/features/dashboard/headline';
import { SourceDrill, drillOf, type SourceTarget } from '@/features/dashboard/source-drill';
import { useSourceText } from '@/features/dashboard/source-note';
import { useLineReport } from '@/features/dashboard/use-analytics';
import { titleKey } from '@/features/dashboard/use-dashboard';
import { useRegisterExport } from '@/features/export/export-store';
import { useExportKit } from '@/features/export/kit';
import { linesPage } from '@/features/export/pages/lines';
import { formatAmount, formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useIsMobile } from '@/lib/use-media';
import { useFilters } from '@/stores/filters';
import { BreakdownTable } from './breakdown-table';
import { LinePicker } from './line-picker';
import { LineTotals } from './line-totals';

const LINE = /^[FA]:[A-Za-z0-9_]{1,40}$/;

/** The line analysed, kept in the address (`l=F:EXTERNAL`) so a link reopens it. */
function useLineParam(): [string, (line: string) => void] {
  const router = useRouter();
  const raw = useRouterState({ select: (s) => (s.location.search as Record<string, unknown>).l });
  const line = typeof raw === 'string' && LINE.test(raw) ? raw : 'F:REVENUE';
  const set = (next: string) => {
    const search = { ...(router.state.location.search as Record<string, unknown>), l: next };
    void router.navigate({ to: '/lines', search: search as never, replace: true });
  };
  return [line, set];
}

function LinesView({ ctx }: { ctx: DashboardContext }) {
  const { t, i18n } = useCodeT();
  const { unit } = useFilters();
  const compact = useIsMobile();
  const [line, setLine] = useLineParam();
  const [drill, setDrill] = useState<SourceTarget | null>(null);
  const query = useLineReport(ctx.request, line);
  const data = query.data;
  const headlineText = useHeadlineText(ctx.labels);
  const source = useSourceText(data?.sources, ctx.labels.version);
  const kit = useExportKit(ctx);
  useRegisterExport(
    data
      ? {
          page: 'LINES',
          build: () => linesPage(data, kit, titleKey(`lines-${data.line}`, ctx.request), source),
        }
      : null,
  );
  const lineLabel = (d: LineReport) =>
    d.line.startsWith('A:') ? ctx.labels.account(d.line.slice(2)) : ctx.labels.family(d.family);

  const open = (d: LineReport, dim: Dim | null, row: LineRow | null, label: string) => {
    const r = ctx.request;
    const head: Dim = d.line.startsWith('A:') ? { kind: 'ACCOUNT' } : { kind: 'FAMILY' };
    const first = d.line.slice(2);
    const dims = dim ? [head, dim] : [head];
    const key = dim && row ? [first, row.code] : [first];
    const range = { from: r.from, to: r.to };
    setDrill({
      label: `${lineLabel(d)} · ${label}`,
      sources: [drillOf(r, d.compare, range, dims, key), drillOf(r, d.reference, range, dims, key)],
    });
  };
  const byAccount = (d: LineReport, row: LineRow) =>
    setDrill({
      label: ctx.labels.account(row.code),
      sources: [d.compare, d.reference].map((v) =>
        drillOf(
          ctx.request,
          v,
          { from: ctx.request.from, to: ctx.request.to },
          [{ kind: 'ACCOUNT' }],
          [row.code],
        ),
      ),
    });

  const picker = <LinePicker view={ctx.view} labels={ctx.labels} value={line} onChange={setLine} />;
  if (query.isError) {
    return (
      <>
        {picker}
        <ErrorState onRetry={() => void query.refetch()} />
      </>
    );
  }
  if (!data) {
    return (
      <div className="flex flex-col gap-4" data-testid="lines-loading">
        {picker}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-72 w-full" />
      </div>
    );
  }
  const name = lineLabel(data);
  const isEmpty = data.total.reference === 0 && data.total.compare === 0;
  const axisLabel = (row: LineRow) => row.label ?? (row.code || t('lines.unassigned'));
  return (
    <>
      {picker}
      <EditableHeadline
        generated={headlineText(data.headline)}
        titleKey={titleKey(`lines-${data.line}`, ctx.request)}
        testId="lines-headline"
      />
      {isEmpty ? (
        <div className="rounded-md border border-border bg-surface shadow-card" data-testid="lines-empty">
          <EmptyState title={t('lines.emptyTitle')} body={t('lines.emptyBody')} />
        </div>
      ) : (
        <>
          <LineTotals
            report={data}
            labels={ctx.labels}
            unit={unit}
            onOpen={() => open(data, null, null, ctx.labels.version(data.compare))}
          />
          <ChartFrame
            titleId="lines-months-title"
            figure={t('common.figure', { n: 1 })}
            title={t('lines.monthsTitle', { line: name })}
            subtitle={t('lines.monthsSubtitle')}
            source={source}
          >
            <div data-testid="lines-months">
              <TrendChart
                periods={data.months.map((m) => formatPeriod(m.period, i18n.language, 'short'))}
                series={[
                  {
                    name: data.compare,
                    values: data.months.map((m) => m.compare),
                    role: 'actual',
                  },
                  {
                    name: data.reference,
                    values: data.months.map((m) => m.reference),
                    role: 'budget',
                  },
                ]}
                format={(v) => formatAmount(v, unit)}
                label={t('lines.monthsTitle', { line: name })}
                className={compact ? 'h-56' : 'h-72'}
              />
            </div>
          </ChartFrame>
          <div className="grid gap-6 2xl:grid-cols-2">
            {data.byAccount.length > 1 ? (
              <BreakdownTable
                id="lines-accounts"
                title={t('lines.byAccount')}
                head={t('common.account')}
                rows={data.byAccount}
                reference={ctx.labels.version(data.reference)}
                compare={ctx.labels.version(data.compare)}
                labelOf={(r) => ctx.labels.account(r.code)}
                unit={unit}
                onOpen={(r) => byAccount(data, r)}
              />
            ) : null}
            <BreakdownTable
              id="lines-entities"
              title={t('lines.byEntity')}
              head={t('common.entity')}
              rows={data.byEntity}
              reference={ctx.labels.version(data.reference)}
              compare={ctx.labels.version(data.compare)}
              labelOf={(r) => ctx.labels.entity(r.code)}
              unit={unit}
              onOpen={(r) => open(data, { kind: 'ENTITY' }, r, ctx.labels.entity(r.code))}
            />
            <BreakdownTable
              id="lines-bus"
              title={t('lines.byBu')}
              head={t('common.bu')}
              rows={data.byBu}
              reference={ctx.labels.version(data.reference)}
              compare={ctx.labels.version(data.compare)}
              labelOf={(r) => ctx.labels.bu(r.code)}
              unit={unit}
              onOpen={(r) => open(data, { kind: 'BU' }, r, ctx.labels.bu(r.code))}
            />
            {data.byAxis.map((a) => (
              <BreakdownTable
                key={a.axis}
                id={`lines-axis-${a.axis}`}
                title={t('lines.byAxis', { axis: a.name })}
                head={a.name}
                rows={a.rows}
                reference={ctx.labels.version(data.reference)}
                compare={ctx.labels.version(data.compare)}
                labelOf={axisLabel}
                unit={unit}
                onOpen={(r) => open(data, { kind: 'AXIS', code: a.axis }, r, axisLabel(r))}
              />
            ))}
          </div>
        </>
      )}
      <p className="text-caption text-text-3" data-testid="lines-source">
        {source}
      </p>
      <SourceDrill target={drill} labels={ctx.labels} unit={unit} onClose={() => setDrill(null)} />
    </>
  );
}

/** D12 — Reporting on one account or family (PRD EX-D12). */
export function LinesPage() {
  const { t } = useCodeT();
  return (
    <DashboardPage
      group="steering"
      nav="lines"
      title={t('lines.title')}
      measure={t('lines.measure')}
      testId="lines-page"
    >
      {(ctx) => <LinesView ctx={ctx} />}
    </DashboardPage>
  );
}
