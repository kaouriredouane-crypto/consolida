import { useState } from 'react';
import { LandingChart } from '@/components/charts/landing-chart';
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
import { useTrendReport } from '@/features/dashboard/use-analytics';
import { titleKey } from '@/features/dashboard/use-dashboard';
import { formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useIsMobile } from '@/lib/use-media';
import { useFilters } from '@/stores/filters';
import { LandingPanel } from './landing-panel';
import { useRegisterExport } from '@/features/export/export-store';
import { useExportKit } from '@/features/export/kit';
import { trendsPage } from '@/features/export/pages/trends';
import { MonthTable } from './month-table';

type Indicator = 'REVENUE' | 'EBITDA' | 'PERSONNEL' | 'NET_RESULT';
type Months = '12' | '24';

function TrendsView({ ctx }: { ctx: DashboardContext }) {
  const { t, tc, locale } = useCodeT();
  const { unit } = useFilters();
  const compact = useIsMobile();
  const [indicator, setIndicator] = useState<Indicator>('NET_RESULT');
  const [months, setMonths] = useState<Months>('12');
  const [drill, setDrill] = useState<SourceTarget | null>(null);
  const query = useTrendReport(ctx.request, months === '24' ? 24 : 12);
  const data = query.data;
  const headlineText = useHeadlineText(ctx.labels);
  const source = useSourceText(data?.sources, ctx.labels.version);
  const series = data?.series.find((s) => s.code === indicator);
  const kit = useExportKit(ctx);
  useRegisterExport(
    data
      ? {
          page: 'TRENDS',
          build: () => trendsPage(data, kit, titleKey(`trends-${months}`, ctx.request), source),
        }
      : null,
  );
  // A family has a single key in the engine; a balance sums several.
  const family = series?.line.startsWith('F:') ? series.line.slice(2) : null;

  const open = (index: number) => {
    const point = series?.points[index];
    if (!point || !family || !data) return;
    const r = ctx.request;
    const range = { from: point.period, to: point.period };
    const dims = [{ kind: 'FAMILY' as const }];
    const sources = [drillOf(r, data.reference, range, dims, [family])];
    if (point.compare !== null) sources.unshift(drillOf(r, data.compare, range, dims, [family]));
    setDrill({ label: `${tc(`kpis.${indicator}`)} · ${formatPeriod(point.period, locale)}`, sources });
  };

  const empty = series && series.points.every((p) => p.reference === 0 && !p.compare);
  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        <SegmentedControl<Indicator>
          label={t('trends.indicator')}
          value={indicator}
          onChange={setIndicator}
          testId="trend-indicator"
          options={(['NET_RESULT', 'REVENUE', 'EBITDA', 'PERSONNEL'] as const).map((c) => ({
            value: c,
            label: tc(`kpis.${c}`),
          }))}
        />
        <SegmentedControl<Months>
          label={t('trends.months')}
          value={months}
          onChange={setMonths}
          testId="trend-months"
          options={[
            { value: '12', label: t('trends.months12') },
            { value: '24', label: t('trends.months24') },
          ]}
        />
      </div>
      {query.isError ? (
        <ErrorState onRetry={() => void query.refetch()} />
      ) : !data || !series ? (
        <div className="flex flex-col gap-4" data-testid="trends-loading">
          <Skeleton className="h-16 w-full" />
          <Skeleton className="h-80 w-full" />
        </div>
      ) : empty ? (
        <div className="rounded-md border border-border bg-surface shadow-card">
          <EmptyState title={t('dashboard.empty.noDataTitle')} body={t('dashboard.empty.noDataBody')} />
        </div>
      ) : (
        <>
          <EditableHeadline
            generated={headlineText(data.headline)}
            titleKey={titleKey(`trends-${months}`, ctx.request)}
            testId="trends-headline"
          />
          <ChartFrame
            titleId="trend-title"
            figure={t('common.figure', { n: 1 })}
            title={t('trends.chartTitle', { indicator: tc(`kpis.${indicator}`) })}
            subtitle={t('trends.chartSubtitle', {
              months,
              last: data.lastActual ? formatPeriod(data.lastActual, locale) : '—',
            })}
            source={source}
          >
            <div data-testid="trend-chart">
              <LandingChart
                points={series.points}
                names={{
                  reference: data.reference,
                  compare: data.compare,
                  prior: data.prior,
                  projection: t('trends.projection'),
                  band: t('trends.band'),
                }}
                unit={unit}
                locale={locale}
                label={t('trends.chartTitle', { indicator: tc(`kpis.${indicator}`) })}
                compact={compact}
                className={compact ? 'h-64' : 'h-96'}
                onSelect={family ? open : undefined}
              />
            </div>
            <p className="mt-2 text-caption text-text-3">
              {family ? t('trends.clickHint') : t('trends.balanceHint')}
            </p>
          </ChartFrame>
          {data.lastActual ? <LandingPanel series={series} reference={data.reference} unit={unit} /> : null}
          <MonthTable series={series} report={data} unit={unit} />
          <SourceDrill target={drill} labels={ctx.labels} unit={unit} onClose={() => setDrill(null)} />
        </>
      )}
    </>
  );
}

/** D05 — Trends and projected landing (PRD EX-D05). */
export function TrendsPage() {
  const { t } = useCodeT();
  return (
    <DashboardPage
      group="steering"
      nav="trends"
      title={t('trends.title')}
      measure={t('trends.measure')}
      testId="trends-page"
    >
      {(ctx) => <TrendsView ctx={ctx} />}
    </DashboardPage>
  );
}
