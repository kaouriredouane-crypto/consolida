import { ArrowDown, ArrowUp } from 'lucide-react';
import { useMemo, useState } from 'react';
import type { HeatmapCell } from '@/backend/generated/HeatmapCell';
import type { HeatmapReport } from '@/backend/generated/HeatmapReport';
import { cn } from '@/lib/cn';
import { formatAmount, formatBps, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/** Colour of a cell: reading (favourable or not) and distance to the threshold. */
function tone(c: HeatmapCell): string {
  if (c.status === 'EMPTY') return 'bg-surface-2/40 text-text-3';
  if (c.status === 'FAVORABLE')
    return c.severity >= 2 ? 'bg-positive/30 text-text' : 'bg-positive/14 text-text';
  if (c.status === 'UNFAVORABLE')
    return c.severity >= 2 ? 'bg-negative/30 text-text' : 'bg-negative/14 text-text';
  return 'text-text';
}

interface Props {
  report: HeatmapReport;
  rowLabel: (code: string) => string;
  columnLabel: (code: string) => string;
  unit: Unit;
  onOpen: (row: string, column: string) => void;
}

/** Sort: a column index (by its variance, most unfavourable first), or the label. */
type Sort = { column: number | 'total' | 'label'; asc: boolean };

function Cell({ c, unit }: { c: HeatmapCell; unit: Unit }) {
  if (c.status === 'EMPTY') return <span aria-hidden="true">—</span>;
  return (
    <span className="flex flex-col items-end leading-tight">
      <span className="font-medium tabular">
        {c.variance > 0 ? '+' : ''}
        {formatAmount(c.variance, unit)}
      </span>
      <span className="text-caption text-text tabular">{formatBps(c.varianceBps, { signed: true })}</span>
    </span>
  );
}

/** Entities (or BUs) × families heat map, sortable, each cell opens its lines. */
export function HeatTable({ report, rowLabel, columnLabel, unit, onOpen }: Props) {
  const { t } = useCodeT();
  const [sort, setSort] = useState<Sort>({ column: 'label', asc: true });
  const rows = useMemo(() => {
    const list = [...report.rows];
    const value = (r: (typeof list)[number]) =>
      sort.column === 'total'
        ? r.total.variance
        : sort.column === 'label'
          ? 0
          : (r.cells[sort.column]?.variance ?? 0);
    list.sort((a, b) =>
      sort.column === 'label'
        ? rowLabel(a.code).localeCompare(rowLabel(b.code)) * (sort.asc ? 1 : -1)
        : (value(a) - value(b)) * (sort.asc ? 1 : -1),
    );
    return list;
  }, [report.rows, sort, rowLabel]);

  const header = (key: Sort['column'], label: string, className?: string) => {
    const active = sort.column === key;
    const Icon = sort.asc ? ArrowUp : ArrowDown;
    return (
      <th
        scope="col"
        aria-sort={active ? (sort.asc ? 'ascending' : 'descending') : 'none'}
        className={cn('px-2 py-2 align-bottom', className)}
      >
        <button
          type="button"
          onClick={() => setSort({ column: key, asc: active ? !sort.asc : true })}
          className="inline-flex max-w-[9rem] items-center gap-1 rounded-sm text-caption font-semibold text-text-2 hover:text-text focus-visible:outline-2 focus-visible:outline-accent"
          data-testid="heat-sort"
        >
          <span className="line-clamp-2 text-balance">{label}</span>
          {active ? <Icon className="size-3 shrink-0" aria-hidden="true" /> : null}
        </button>
      </th>
    );
  };

  const cellButton = (row: string, column: string, c: HeatmapCell, label: string) => (
    <td key={column} className={cn('border-s border-border/50 p-0 text-end', tone(c))}>
      {c.status === 'EMPTY' ? (
        <span className="block px-2 py-2">
          <Cell c={c} unit={unit} />
        </span>
      ) : (
        <button
          type="button"
          onClick={() => onOpen(row, column)}
          className="block w-full px-2 py-2 hover:outline hover:outline-1 hover:outline-accent focus-visible:outline-2 focus-visible:outline-accent"
          data-testid="heat-cell"
          data-row={row}
          data-column={column}
          data-status={c.status}
        >
          <span className="sr-only">
            {t('heatmap.cellLabel', { row: label, column: columnLabel(column) })}{' '}
          </span>
          <Cell c={c} unit={unit} />
          <span className="sr-only"> {t('heatmap.cellAction')}</span>
        </button>
      )}
    </td>
  );

  return (
    <div
      tabIndex={0}
      className="scroll-region overflow-x-auto rounded-md border border-border bg-surface shadow-card"
    >
      <table className="w-full min-w-[720px] text-small" data-testid="heat-table">
        <caption className="sr-only">{t('heatmap.title')}</caption>
        <thead className="border-b border-border">
          <tr>
            {header(
              'label',
              report.rowsBy === 'BU' ? t('common.bu') : t('common.entity'),
              'sticky start-0 z-10 bg-surface text-start',
            )}
            {report.columns.map((c, i) => header(i, columnLabel(c), 'text-end'))}
            {header('total', t('heatmap.total'), 'border-s border-border text-end')}
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => (
            <tr key={r.code} className="border-b border-border/60" data-testid="heat-row" data-code={r.code}>
              <th
                scope="row"
                className="sticky start-0 z-10 bg-surface px-3 py-2 text-start font-medium text-text"
              >
                <span className="block max-w-[12rem] truncate">{rowLabel(r.code)}</span>
                {report.rowsBy === 'BU' ? (
                  <span className="block text-caption font-normal text-text-3">{r.entity}</span>
                ) : null}
              </th>
              {r.cells.map((c, i) => cellButton(r.code, report.columns[i] ?? '', c, rowLabel(r.code)))}
              <td className={cn('border-s border-border p-0 text-end font-semibold', tone(r.total))}>
                <span className="block px-2 py-2">
                  <Cell c={r.total} unit={unit} />
                </span>
              </td>
            </tr>
          ))}
        </tbody>
        <tfoot>
          <tr className="border-t-2 border-border font-semibold">
            <th scope="row" className="sticky start-0 z-10 bg-surface px-3 py-2 text-start text-text">
              {t('common.total')}
            </th>
            {report.totals.map((c, i) => (
              <td key={i} className="border-s border-border/50 px-2 py-2 text-end">
                <Cell c={c} unit={unit} />
              </td>
            ))}
            <td className="border-s border-border px-2 py-2 text-end" data-testid="heat-total">
              <Cell c={report.total} unit={unit} />
            </td>
          </tr>
        </tfoot>
      </table>
    </div>
  );
}
