import { Info, ListCollapse, ListTree } from 'lucide-react';
import { useMemo, useState } from 'react';
import type { PnlStatement } from '@/backend/generated/PnlStatement';
import { FinancialTable, type Column } from '@/components/financial-table/financial-table';
import { Button } from '@/components/ui/button';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { ExportMenu } from '@/features/export/export-menu';
import { ShareMenu } from '@/features/share/share-menu';
import { useRegisterExport } from '@/features/export/export-store';
import { useExportKit } from '@/features/export/kit';
import { pnlPage } from '@/features/export/pages/pnl';
import { Skeleton } from '@/components/ui/skeleton';
import { useWarningText } from '@/features/consolidation/coverage-panel';
import { DashboardGate, type DashboardContext } from '@/features/dashboard/dashboard-gate';
import { DrillNavigator, type DrillTarget } from '@/features/dashboard/drill-navigator';
import { useFilterTexts } from '@/features/dashboard/filter-fields';
import { EditableHeadline, useHeadlineText } from '@/features/dashboard/headline';
import { useSourceText } from '@/features/dashboard/source-note';
import { useRowLabel } from '@/features/dashboard/statement';
import { titleKey, usePnlStatement } from '@/features/dashboard/use-dashboard';
import { formatCompact } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

function PnlSkeleton() {
  return (
    <div className="mx-auto max-w-[1280px]" data-testid="pnl-loading">
      <Skeleton className="h-9 w-96 max-w-full" />
      <Skeleton className="mt-3 h-4 w-[32rem] max-w-full" />
      <Skeleton className="mt-8 h-16 w-full" />
      <div className="mt-6 flex flex-col gap-1.5">
        {Array.from({ length: 14 }, (_, i) => (
          <Skeleton key={i} className="h-9 w-full" />
        ))}
      </div>
    </div>
  );
}

const DEFAULT_OPEN = ['F:REVENUE', 'F:PERSONNEL'];

function Coverage({ data, ctx }: { data: PnlStatement; ctx: DashboardContext }) {
  const { t } = useCodeT();
  const cov = data.coverage;
  if (!cov) return null;
  const total = cov.complete.length + cov.chargesOnly.length + cov.revenueOnly.length;
  return (
    <p className="flex items-start gap-2 text-small text-text-2" data-testid="coverage">
      <Info className="mt-0.5 size-4 shrink-0 text-accent" aria-hidden="true" />
      <span>
        <span className="font-semibold text-text">{t('pnl.coverageTitle')} · </span>
        {t('pnl.coverage', {
          complete: String(cov.complete.length),
          total: String(total),
          charges: formatCompact(Math.abs(cov.unallocatedCosts)),
          chargesBus: cov.chargesOnly.map(ctx.labels.bu).join(', ') || '—',
          products: formatCompact(cov.unmatchedRevenue),
          productsBus: cov.revenueOnly.map(ctx.labels.bu).join(', ') || '—',
        })}
        {' · '}
        {t('pnl.marginComplete', { value: formatCompact(cov.marginCompleteScope) })}
      </span>
    </p>
  );
}

function PnlView({ ctx }: { ctx: DashboardContext }) {
  const { t } = useCodeT();
  const { unit, mode } = useFilters();
  const { request, labels } = ctx;
  const statement = usePnlStatement(request);
  const data = statement.data;
  const labelOf = useRowLabel(labels);
  const headlineText = useHeadlineText(labels);
  const texts = useFilterTexts(ctx.view, ctx.structure, ctx.resolved);
  const source = useSourceText(data?.sources, labels.version);
  const warningText = useWarningText();
  const [expanded, setExpanded] = useState<Set<string>>(() => new Set(DEFAULT_OPEN));
  const [target, setTarget] = useState<DrillTarget | null>(null);
  const kit = useExportKit(ctx);
  useRegisterExport(
    data ? { page: 'PNL', build: () => pnlPage(data, kit, titleKey('pnl', request), source) } : null,
  );

  const priorCode = data?.prior ?? null;
  const hasLanding = data?.hasLanding ?? false;
  const columns = useMemo(() => {
    const cols: { id: Column; label: string }[] = [
      { id: 'reference', label: request.reference },
      { id: 'compare', label: request.compare },
      { id: 'variance', label: t('common.variance') },
      { id: 'variancePct', label: t('common.variancePct') },
    ];
    if (priorCode) cols.push({ id: 'prior', label: t('pnl.priorColumn', { version: priorCode }) });
    if (hasLanding) cols.push({ id: 'landing', label: t('common.landing') });
    return cols;
  }, [request, priorCode, hasLanding, t]);

  const modeLabel = mode === 'consolidated' ? t('filters.consolidated') : t('filters.aggregated');
  const prior =
    data?.prior && data.priorFrom && data.priorTo
      ? { version: data.prior, from: data.priorFrom, to: data.priorTo }
      : null;

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.steering'), t('nav.pnl')]}
        title={t('pnl.title')}
        subtitle={t('common.scopeLine', {
          measure: t('pnl.measure'),
          unit: t(`units.${unit}`),
          period: texts.months,
          scope: texts.perimeter,
          mode: modeLabel.toLowerCase(),
        })}
        actions={
          <>
            <ShareMenu />
            <ExportMenu />
          </>
        }
      />
      {statement.isError ? (
        <ErrorState onRetry={() => void statement.refetch()} />
      ) : !data ? (
        <div className="flex flex-col gap-1.5" data-testid="pnl-loading">
          <Skeleton className="h-16 w-full" />
          {Array.from({ length: 12 }, (_, i) => (
            <Skeleton key={i} className="h-9 w-full" />
          ))}
        </div>
      ) : data.rows.length === 0 ? (
        <div className="rounded-md border border-border bg-surface shadow-card">
          <EmptyState title={t('dashboard.empty.noDataTitle')} body={t('dashboard.empty.noDataBody')} />
        </div>
      ) : (
        <>
          <EditableHeadline
            generated={headlineText(data.headline)}
            titleKey={titleKey('pnl', request)}
            testId="pnl-headline"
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
          <div className="flex flex-wrap items-center justify-between gap-3">
            <p className="text-small text-text-2">{t('pnl.clickHint')}</p>
            <div className="flex items-center gap-2">
              <Button
                variant="ghost"
                size="sm"
                onClick={() =>
                  setExpanded(new Set(data.rows.filter((r) => r.hasChildren && r.level < 1).map((r) => r.id)))
                }
              >
                <ListTree aria-hidden="true" />
                {t('common.expandAll')}
              </Button>
              <Button variant="ghost" size="sm" onClick={() => setExpanded(new Set())}>
                <ListCollapse aria-hidden="true" />
                {t('common.collapseAll')}
              </Button>
            </div>
          </div>
          <FinancialTable
            rows={data.rows}
            columns={columns}
            expanded={expanded}
            onToggle={(id) =>
              setExpanded((prev) => {
                const next = new Set(prev);
                if (next.has(id)) next.delete(id);
                else next.add(id);
                return next;
              })
            }
            labelOf={labelOf}
            unit={unit}
            selected={target ? { rowId: target.rowId, column: target.column } : null}
            onSelect={(row, column) => setTarget({ rowId: row.id, column })}
            caption={t('pnl.title')}
            footer={<Coverage data={data} ctx={ctx} />}
          />
          <p className="text-caption text-text-3" data-testid="pnl-source">
            {source}
          </p>
          <DrillNavigator
            target={target}
            rows={data.rows}
            request={request}
            prior={prior}
            labels={labels}
            unit={unit}
            onClose={() => setTarget(null)}
          />
        </>
      )}
    </div>
  );
}

/** D02 — Income statement by intermediate balances (DESIGN §7, screen 3). */
export function PnlPage() {
  const { t } = useCodeT();
  return (
    <DashboardGate
      skeleton={<PnlSkeleton />}
      header={
        <PageHeader
          breadcrumb={[t('nav.groups.steering'), t('nav.pnl')]}
          title={t('pnl.title')}
          subtitle={t('pnl.measure')}
        />
      }
    >
      {(ctx) => <PnlView ctx={ctx} />}
    </DashboardGate>
  );
}
