import { ArrowLeft, ChevronRight } from 'lucide-react';
import { useEffect, useMemo, useRef, useState } from 'react';
import type { DashboardRequest } from '@/backend/generated/DashboardRequest';
import type { StatementRow } from '@/backend/generated/StatementRow';
import { ErrorState } from '@/components/ui/error-state';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { VarianceText } from '@/components/ui/variance';
import { Line } from '@/features/consolidation/drill-sheet';
import { useDrill, type Labels } from '@/features/consolidation/use-consolidation';
import { useImports } from '@/features/import/history/use-history';
import { flyTo } from '@/lib/figure-flight';
import { formatAmount, formatBps, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { childrenOf, drillRequestOf, useRowLabel, type StatementColumn } from './statement';

export interface DrillTarget {
  rowId: string;
  column: StatementColumn;
}

interface Props {
  target: DrillTarget | null;
  rows: StatementRow[];
  request: DashboardRequest;
  prior: { version: string; from: string; to: string } | null;
  labels: Labels;
  unit: Unit;
  onClose: () => void;
}

type Source = 'reference' | 'compare' | 'prior';

const sourceOf = (c: StatementColumn): Source =>
  c === 'reference' ? 'reference' : c === 'prior' ? 'prior' : 'compare';

/**
 * Drill-down from a figure to the imported lines (EX-D10): a breadcrumb
 * of the statement levels, the rows below, then the source lines.
 */
export function DrillNavigator(props: Props) {
  const { target } = props;
  // A new target restarts the navigation.
  return target ? <Navigator key={`${target.rowId}|${target.column}`} {...props} target={target} /> : null;
}

function Navigator({ target, rows, request, prior, labels, unit, onClose }: Props & { target: DrillTarget }) {
  const { t } = useCodeT();
  const labelOf = useRowLabel(labels);
  const byId = useMemo(() => new Map(rows.map((r) => [r.id, r])), [rows]);
  const [path, setPath] = useState<string[]>(() => {
    // Ancestors of the target, so that « back » climbs the statement.
    const ids: string[] = [];
    let current = byId.get(target.rowId);
    while (current) {
      ids.unshift(current.id);
      current = current.parentId ? byId.get(current.parentId) : undefined;
    }
    return ids;
  });
  const [source, setSource] = useState<Source>(sourceOf(target.column));
  const [open, setOpen] = useState(true);
  const row = byId.get(path[path.length - 1] ?? '');
  const children = row ? childrenOf(rows, row) : [];
  const drill = useDrill(row ? drillRequestOf(row, source, request, prior) : null);
  const imports = useImports();
  const batches = useMemo(() => new Map((imports.data ?? []).map((b) => [b.id, b])), [imports.data]);

  const versionLabel = (s: Source) =>
    s === 'reference' ? request.reference : s === 'compare' ? request.compare : (prior?.version ?? '');
  const valueOf = (r: StatementRow, s: Source) =>
    s === 'reference' ? r.figures.reference : s === 'compare' ? r.figures.compare : r.figures.prior;
  // « Le chiffre qui remonte »: the opened figure lands on its slot.
  const valueRef = useRef<HTMLElement>(null);
  const referenceRef = useRef<HTMLElement>(null);
  const varianceRef = useRef<HTMLElement>(null);
  useEffect(() => {
    const frame = requestAnimationFrame(() =>
      flyTo({ value: valueRef.current, reference: referenceRef.current, variance: varianceRef.current }),
    );
    return () => cancelAnimationFrame(frame);
  }, []);
  const close = () => {
    setOpen(false);
    onClose();
  };

  return (
    <SidePanel
      open={open}
      onOpenChange={(o) => !o && close()}
      title={t('drill.title')}
      description={row ? `${labelOf(row)} · ${labels.version(versionLabel(source))}` : undefined}
    >
      {!row ? null : (
        <div className="flex flex-col gap-5" data-testid="drill-navigator">
          <nav aria-label={t('drill.breadcrumb')} className="flex flex-wrap items-center gap-1 text-small">
            {path.length > 1 ? (
              <button
                type="button"
                onClick={() => setPath((p) => p.slice(0, -1))}
                className="me-1 inline-flex items-center gap-1 rounded-sm px-1.5 py-0.5 font-medium text-accent hover:bg-accent-soft"
                data-testid="drill-back"
              >
                <ArrowLeft className="rtl:-scale-x-100 size-3.5" aria-hidden="true" />
                {t('drill.back')}
              </button>
            ) : null}
            <ol className="flex flex-wrap items-center gap-1 text-text-2" data-testid="drill-breadcrumb">
              {path.map((id, i) => {
                const r = byId.get(id);
                const last = i === path.length - 1;
                return (
                  <li key={id} className="flex items-center gap-1">
                    {i > 0 ? (
                      <ChevronRight className="rtl:-scale-x-100 size-3 text-text-3" aria-hidden="true" />
                    ) : null}
                    {last ? (
                      <span className="font-medium text-text" aria-current="page">
                        {r ? labelOf(r) : id}
                      </span>
                    ) : (
                      <button
                        type="button"
                        className="rounded-sm hover:text-text hover:underline"
                        onClick={() => setPath((p) => p.slice(0, i + 1))}
                      >
                        {r ? labelOf(r) : id}
                      </button>
                    )}
                  </li>
                );
              })}
            </ol>
          </nav>

          <SegmentedControl<Source>
            label={t('drill.version')}
            value={source}
            onChange={setSource}
            testId="drill-source"
            options={[
              { value: 'compare', label: request.compare },
              { value: 'reference', label: request.reference },
              ...(prior ? [{ value: 'prior' as const, label: prior.version }] : []),
            ]}
          />

          <dl className="grid grid-cols-3 gap-3 rounded-md border border-border bg-surface-2/60 p-4">
            <div>
              <dt className="caption-label text-text-3">{request.compare}</dt>
              <dd ref={valueRef} className="mt-1 text-h3 font-semibold tabular" data-testid="drill-value">
                {formatAmount(row.figures.compare, unit)}
              </dd>
            </div>
            <div>
              <dt className="caption-label text-text-3">{request.reference}</dt>
              <dd ref={referenceRef} className="mt-1 text-h3 font-semibold text-text-2 tabular">
                {formatAmount(row.figures.reference, unit)}
              </dd>
            </div>
            <div>
              <dt className="caption-label text-text-3">{t('common.variance')}</dt>
              <dd
                ref={varianceRef}
                className="mt-1 text-h3 font-semibold tabular"
                data-testid="drill-variance"
              >
                <VarianceText favorable={row.figures.favorable}>
                  {row.figures.variance > 0 ? '+' : ''}
                  {formatAmount(row.figures.variance, unit)}
                </VarianceText>
              </dd>
              <dd className="text-caption text-text-3 tabular">
                {formatBps(row.figures.varianceBps, { signed: true })}
              </dd>
            </div>
          </dl>

          {children.length > 0 ? (
            <section>
              <h3 className="caption-label text-text-3">{t('drill.below')}</h3>
              <ul className="mt-2 divide-y divide-border/60" data-testid="drill-children">
                {children.map((c) => (
                  <li key={c.id}>
                    <button
                      type="button"
                      onClick={() => setPath((p) => [...p, c.id])}
                      className="flex w-full items-center justify-between gap-3 rounded-sm px-2 py-2.5 text-start hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-accent"
                      data-testid="drill-child"
                      data-row={c.id}
                    >
                      <span className="min-w-0 truncate text-body text-text">{labelOf(c)}</span>
                      <span className="flex shrink-0 items-center gap-2 text-body tabular">
                        {formatAmount(valueOf(c, source) ?? 0, unit)}
                        <ChevronRight className="rtl:-scale-x-100 size-4 text-text-3" aria-hidden="true" />
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            </section>
          ) : null}

          <section>
            <h3 className="caption-label text-text-3">{t('drill.lines')}</h3>
            {row.kind === 'SUBTOTAL' ? (
              <p className="mt-2 text-small text-text-2">{t('drill.balanceHint')}</p>
            ) : drill.isError ? (
              <ErrorState onRetry={() => void drill.refetch()} />
            ) : !drill.data ? (
              <div className="mt-2 flex flex-col gap-2">
                {Array.from({ length: 4 }, (_, i) => (
                  <Skeleton key={i} className="h-14 w-full" />
                ))}
              </div>
            ) : (
              <div data-testid="conso-drill">
                <p className="mt-1 text-small text-text-2">
                  {t(
                    drill.data.count > drill.data.lines.length
                      ? 'consolidation.drill.countTruncated'
                      : 'consolidation.drill.count',
                    { count: String(drill.data.count), shown: String(drill.data.lines.length) },
                  )}
                  {' · '}
                  <span className="font-medium text-text tabular" data-testid="drill-total">
                    {formatAmount(drill.data.total, unit)}
                  </span>
                </p>
                <ul className="source-cascade mt-2">
                  {drill.data.lines.map((l, i) => (
                    <Line
                      key={`${l.origin}-${l.fact ?? i}-${i}`}
                      line={l}
                      labels={labels}
                      unit={unit}
                      batch={l.batch !== null ? batches.get(l.batch) : undefined}
                    />
                  ))}
                </ul>
              </div>
            )}
          </section>
        </div>
      )}
    </SidePanel>
  );
}
