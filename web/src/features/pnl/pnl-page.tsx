import { Info, ListCollapse, ListTree } from 'lucide-react';
import { useCallback, useMemo, useState } from 'react';
import type { DemoSnapshot } from '@/backend';
import type { PnlRow } from '@/backend/generated/PnlRow';
import { DemoDataBanner } from '@/components/demo-data-banner';
import { DemoGate } from '@/components/demo-gate';
import { FinancialTable, type Column } from '@/components/financial-table/financial-table';
import { Button } from '@/components/ui/button';
import { PageHeader } from '@/components/ui/page-header';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import type { Lookup } from '@/demo/use-demo';
import { formatBps, formatCompact } from '@/lib/format';
import { lineLabelKey, useCodeT } from '@/lib/i18n-helpers';
import { useFilters, type ConsolidationMode } from '@/stores/filters';
import { DrillPanel } from './drill-panel';

function PnlSkeleton() {
  return (
    <div className="mx-auto max-w-[1280px]">
      <Skeleton className="h-9 w-96 max-w-full" />
      <Skeleton className="mt-3 h-4 w-[32rem] max-w-full" />
      <Skeleton className="mt-8 h-14 w-full" />
      <div className="mt-6 flex flex-col gap-1.5">
        {Array.from({ length: 14 }, (_, i) => (
          <Skeleton key={i} className="h-9 w-full" />
        ))}
      </div>
    </div>
  );
}

function PnlView({ data, lookup }: { data: DemoSnapshot; lookup: Lookup }) {
  const { t, tc } = useCodeT();
  const { mode, setMode, unit } = useFilters();
  const rows = mode === 'consolidated' ? data.pnl.consolidated : data.pnl.aggregated;
  const [expanded, setExpanded] = useState<Set<string>>(() => new Set(['F:REVENUE', 'F:PERSONNEL']));
  const [selection, setSelection] = useState<{ rowId: string; column: Column } | null>(null);

  const labelOf = useCallback(
    (row: PnlRow) => {
      if (row.kind === 'ENTITY') return lookup.entityShort(row.code);
      if (row.kind === 'BU') return lookup.buName(row.code);
      if (row.kind === 'ACCOUNT') return `${row.code} · ${tc(lineLabelKey(row.kind, row.code))}`;
      return tc(lineLabelKey(row.kind, row.code));
    },
    [lookup, tc],
  );

  const byId = useMemo(() => new Map(rows.map((r) => [r.id, r])), [rows]);
  const selectedRow = selection ? (byId.get(selection.rowId) ?? null) : null;
  const path = useMemo(() => {
    const items: string[] = [];
    let current = selectedRow;
    while (current) {
      items.unshift(labelOf(current));
      current = current.parentId ? (byId.get(current.parentId) ?? null) : null;
    }
    return [t('pnl.table'), ...items];
  }, [selectedRow, byId, labelOf, t]);

  const net = byId.get('S:NET_RESULT')?.figures;
  const cov = data.pnl.coverage;
  const toggle = (id: string) =>
    setExpanded((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  const unitLabel = tc(`units.${unit}`);
  const modeLabel = mode === 'consolidated' ? t('filters.consolidated') : t('filters.aggregated');

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.steering'), t('nav.pnl')]}
        title={t('pnl.title')}
        subtitle={t('pnl.subtitle', { mode: modeLabel.toLowerCase(), unit: unitLabel })}
      />
      <DemoDataBanner />
      {net ? (
        <p
          data-testid="pnl-headline"
          className="rounded-md border border-border bg-surface px-5 py-4 text-h2 font-semibold text-balance shadow-card"
        >
          {t(net.favorable ? 'pnl.headline.above' : 'pnl.headline.below', {
            actual: formatCompact(net.actual),
            variance: formatCompact(Math.abs(net.variance)),
            pct: formatBps(Math.abs(net.varianceBps ?? 0)),
          })}
        </p>
      ) : null}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <SegmentedControl<ConsolidationMode>
            label={t('filters.mode')}
            value={mode}
            onChange={setMode}
            testId="pnl-mode"
            options={[
              { value: 'aggregated', label: t('filters.aggregated') },
              { value: 'consolidated', label: t('filters.consolidated') },
            ]}
          />
          <p className="hidden text-small text-text-2 lg:block">{t('pnl.modeHint')}</p>
        </div>
        <div className="flex items-center gap-2">
          <Button
            variant="ghost"
            size="sm"
            onClick={() =>
              setExpanded(new Set(rows.filter((r) => r.hasChildren && r.level < 2).map((r) => r.id)))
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
        rows={rows}
        expanded={expanded}
        onToggle={toggle}
        labelOf={labelOf}
        unit={unit}
        selected={selection}
        onSelect={(row, column) => setSelection({ rowId: row.id, column })}
        caption={t('pnl.title')}
        footer={
          <p className="flex items-start gap-2 text-small text-text-2" data-testid="coverage">
            <Info className="mt-0.5 size-4 shrink-0 text-accent" aria-hidden="true" />
            <span>
              <span className="font-semibold text-text">{t('pnl.coverageTitle')} · </span>
              {t('pnl.coverage', {
                complete: String(cov.completeBus),
                total: String(cov.totalBus),
                charges: formatCompact(Math.abs(cov.unallocatedCosts)),
                chargesBus: cov.chargesOnly.map((c) => lookup.buName(c.buCode)).join(', '),
                products: formatCompact(cov.unmatchedRevenue),
                productsBus: cov.productsOnly.map((c) => lookup.buName(c.buCode)).join(', '),
              })}
              {' · '}
              {t('pnl.marginComplete', { value: formatCompact(cov.marginCompleteScope) })}
            </span>
          </p>
        }
      />
      <p className="text-caption text-text-3">
        {t('pnl.clickHint')} · {t('common.source')}
      </p>
      <DrillPanel
        data={data}
        lookup={lookup}
        row={selectedRow}
        column={selection?.column ?? 'actual'}
        path={path}
        consolidated={mode === 'consolidated'}
        onClose={() => setSelection(null)}
      />
    </div>
  );
}

/** D02 — Consolidated income statement (DESIGN §7, screen 3). */
export function PnlPage() {
  return (
    <DemoGate skeleton={<PnlSkeleton />}>
      {(data, lookup) => <PnlView data={data} lookup={lookup} />}
    </DemoGate>
  );
}
