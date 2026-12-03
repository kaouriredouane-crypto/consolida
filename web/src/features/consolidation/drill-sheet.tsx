import { FileSpreadsheet } from 'lucide-react';
import type { DrillLine } from '@/backend/generated/DrillLine';
import type { ImportBatch } from '@/backend/generated/ImportBatch';
import type { Origin } from '@/backend/generated/Origin';
import { ErrorState } from '@/components/ui/error-state';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip, type Tone } from '@/components/ui/status-chip';
import { formatAmount, formatCents, formatDecimalString, formatPeriod, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import type { CellRef } from './pnl-tab';
import { useDrill, type Labels } from './use-consolidation';

const originTone: Record<Origin, Tone> = {
  FACT: 'neutral',
  ELIMINATION: 'accent',
  IC_RECLASS: 'warning',
  ALLOCATED_IN: 'positive',
  ALLOCATED_OUT: 'positive',
};

export function Line({
  line,
  labels,
  unit,
  batch,
}: {
  line: DrillLine;
  labels: Labels;
  unit: Unit;
  /** The import batch of the line, for its file, author and date. */
  batch?: ImportBatch | undefined;
}) {
  const { t, tc, locale } = useCodeT();
  return (
    <li
      className="border-b border-border/60 py-3 last:border-b-0"
      data-testid="drill-line"
      data-origin={line.origin}
    >
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <StatusChip tone={originTone[line.origin]}>{tc(`consolidation.origins.${line.origin}`)}</StatusChip>
          <p className="mt-1 truncate text-body font-medium">
            {labels.bu(line.bu)} · {formatPeriod(line.period, locale, 'short')}
          </p>
          <p className="truncate text-small text-text-2">
            {line.sourceCode ? `${line.sourceCode} ${line.sourceLabel}` : labels.account(line.line)}
            {line.partner
              ? ` · ${t('consolidation.drill.partner', { entity: labels.entity(line.partner) })}`
              : ''}
            {line.key ? ` · ${t('consolidation.drill.key', { key: line.key })}` : ''}
          </p>
        </div>
        <span className="shrink-0 text-body font-semibold tabular" title={formatCents(line.cents)}>
          {formatAmount(line.cents, unit)}
        </span>
      </div>
      {line.batch !== null ? (
        <p className="mt-1 flex items-center gap-1.5 text-caption text-text-3">
          <FileSpreadsheet aria-hidden="true" className="size-3.5" />
          {t('consolidation.drill.source', { batch: String(line.batch), row: String(line.row ?? '—') })}
          {line.fx
            ? ` · ${t('consolidation.drill.fx', {
                pair: `${line.fx.from}/${line.fx.to}`,
                rate: formatDecimalString(line.fx.rate),
                type: line.fx.rateType,
                period: formatPeriod(line.fx.period, locale, 'short'),
              })}`
            : ''}
        </p>
      ) : null}
      {batch ? (
        <p className="mt-0.5 truncate text-caption text-text-3" data-testid="drill-batch">
          {t('consolidation.drill.batch', {
            file: batch.sheet ? `${batch.fileName} · ${batch.sheet}` : batch.fileName,
            user: batch.createdBy,
            date: new Date(batch.createdAt).toLocaleDateString(locale),
          })}
        </p>
      ) : null}
    </li>
  );
}

/** Source lines of a figure (CLAUDE.md §6.8), in a side panel. */
export function DrillSheet({
  cell,
  labels,
  unit,
  onClose,
}: {
  cell: CellRef | null;
  labels: Labels;
  unit: Unit;
  onClose: () => void;
}) {
  const { t } = useCodeT();
  const drill = useDrill(cell ? { query: cell.query, version: cell.version, key: cell.key } : null);
  const data = drill.data;
  return (
    <SidePanel
      open={cell !== null}
      onOpenChange={(o) => !o && onClose()}
      title={t('drill.title')}
      description={cell ? `${cell.label} · ${cell.version}` : undefined}
    >
      {drill.isError ? (
        <ErrorState onRetry={() => void drill.refetch()} />
      ) : !data ? (
        <div className="flex flex-col gap-2">
          {Array.from({ length: 6 }, (_, i) => (
            <Skeleton key={i} className="h-14 w-full" />
          ))}
        </div>
      ) : (
        <div data-testid="conso-drill">
          <p className="caption-label text-text-3">{t('common.total')}</p>
          <p className="mt-1 text-display font-semibold tracking-tight tabular" data-testid="drill-total">
            {formatAmount(data.total, unit)}
          </p>
          <p className="mt-1 text-small text-text-2">
            {t(
              data.count > data.lines.length
                ? 'consolidation.drill.countTruncated'
                : 'consolidation.drill.count',
              {
                count: String(data.count),
                shown: String(data.lines.length),
              },
            )}
          </p>
          <ul className="mt-4">
            {data.lines.map((l, i) => (
              <Line key={`${l.origin}-${l.fact ?? i}-${i}`} line={l} labels={labels} unit={unit} />
            ))}
          </ul>
        </div>
      )}
    </SidePanel>
  );
}
