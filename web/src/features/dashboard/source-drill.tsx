import { useMemo, useState } from 'react';
import type { DrillRequest } from '@/backend/generated/DrillRequest';
import type { Alignment } from '@/backend/generated/Alignment';
import { ErrorState } from '@/components/ui/error-state';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { Line } from '@/features/consolidation/drill-sheet';
import { useDrill, type Labels } from '@/features/consolidation/use-consolidation';
import { useImports } from '@/features/import/history/use-history';
import { formatAmount, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/** A figure to trace back to its imported lines (EX-D10). */
export interface SourceTarget {
  /** What the figure is (« Charges de personnel · Université A »). */
  label: string;
  /** One request per version that makes the figure (compared first). */
  sources: DrillRequest[];
  /** Note shown above the lines (a landing mixes actual and budget…). */
  note?: string | undefined;
}

interface Props {
  target: SourceTarget | null;
  labels: Labels;
  unit: Unit;
  onClose: () => void;
}

/** Side panel listing the source lines of a figure, version by version. */
export function SourceDrill(props: Props) {
  const { target } = props;
  return target ? <Panel key={target.label} {...props} target={target} /> : null;
}

function Panel({ target, labels, unit, onClose }: Props & { target: SourceTarget }) {
  const { t } = useCodeT();
  const [open, setOpen] = useState(true);
  const [index, setIndex] = useState(0);
  const request = target.sources[index] ?? null;
  const drill = useDrill(request);
  const imports = useImports();
  const batches = useMemo(() => new Map((imports.data ?? []).map((b) => [b.id, b])), [imports.data]);
  const close = () => {
    setOpen(false);
    onClose();
  };
  return (
    <SidePanel
      open={open}
      onOpenChange={(o) => !o && close()}
      title={t('drill.title')}
      description={request ? `${target.label} · ${labels.version(request.version)}` : target.label}
    >
      <div className="flex flex-col gap-4" data-testid="source-drill">
        {target.sources.length > 1 ? (
          <SegmentedControl<string>
            label={t('drill.version')}
            value={String(index)}
            onChange={(v) => setIndex(Number(v))}
            testId="drill-source"
            options={target.sources.map((s, i) => ({ value: String(i), label: s.version }))}
          />
        ) : null}
        {target.note ? <p className="text-small text-text-2">{target.note}</p> : null}
        {drill.isError ? (
          <ErrorState onRetry={() => void drill.refetch()} />
        ) : !drill.data ? (
          <div className="flex flex-col gap-2">
            {Array.from({ length: 5 }, (_, i) => (
              <Skeleton key={i} className="h-14 w-full" />
            ))}
          </div>
        ) : (
          <div data-testid="conso-drill">
            <p className="caption-label text-text-3">{t('common.total')}</p>
            <p className="mt-1 text-h2 font-semibold tracking-tight tabular" data-testid="drill-total">
              {formatAmount(drill.data.total, unit)}
            </p>
            <p className="mt-1 text-small text-text-2">
              {t(
                drill.data.count > drill.data.lines.length
                  ? 'consolidation.drill.countTruncated'
                  : 'consolidation.drill.count',
                { count: String(drill.data.count), shown: String(drill.data.lines.length) },
              )}
            </p>
            <ul className="mt-3">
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
      </div>
    </SidePanel>
  );
}

/** Version whose months a dashboard shows, for the alignment of the drills. */
export function anchorOf(r: { alignment: Alignment; compare: string }): string | null {
  return r.alignment === 'FISCAL_YEAR' ? r.compare : null;
}

/** Drill request of a key over a range, for one version. */
export function drillOf(
  filters: {
    perimeter: DrillRequest['query']['perimeter'];
    mode: DrillRequest['query']['mode'];
    allocation: boolean;
    /** Alignment of the dashboard and the version its months belong to. */
    alignment: Alignment;
    compare: string;
  },
  version: string,
  range: { from: string; to: string },
  dims: DrillRequest['query']['dims'],
  key: string[],
): DrillRequest {
  return {
    query: {
      perimeter: filters.perimeter,
      from: range.from,
      to: range.to,
      versions: [version],
      mode: filters.mode,
      allocation: filters.allocation,
      dims,
      alignTo: anchorOf(filters),
    },
    version,
    key,
  };
}
