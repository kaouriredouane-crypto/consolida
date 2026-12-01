import { ChevronRight } from 'lucide-react';
import { useMemo, type KeyboardEvent } from 'react';
import type { Figures } from '@/backend/generated/Figures';
import type { PnlRow } from '@/backend/generated/PnlRow';
import { Tooltip } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { formatAmount, formatBps, formatCents, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

export type Column = 'budget' | 'actual' | 'variance' | 'variancePct' | 'prior' | 'landing';
export const COLUMNS: Column[] = ['budget', 'actual', 'variance', 'variancePct', 'prior', 'landing'];

interface FinancialTableProps {
  rows: PnlRow[];
  expanded: Set<string>;
  onToggle: (id: string) => void;
  labelOf: (row: PnlRow) => string;
  unit: Unit;
  selected?: { rowId: string; column: Column } | null;
  onSelect: (row: PnlRow, column: Column) => void;
  caption: string;
  footer?: React.ReactNode;
}

function cellText(f: Figures, column: Column, unit: Unit): string {
  switch (column) {
    case 'variancePct':
      return formatBps(f.varianceBps, { signed: true });
    case 'variance':
      return `${f.variance > 0 ? '+' : ''}${formatAmount(f.variance, unit)}`;
    default:
      return formatAmount(f[column], unit);
  }
}

/**
 * Financial table (DESIGN §5): sticky header, frozen first column,
 * expandable rows, subtotals in 600 weight with a top rule, variance
 * columns coloured by their reading, cell selection → detail panel.
 * Totals come from the core; the table never computes them.
 */
export function FinancialTable(props: FinancialTableProps) {
  const { rows, expanded, onToggle, labelOf, unit, selected, onSelect, caption, footer } = props;
  const { t, tc } = useCodeT();

  const visible = useMemo(() => {
    const byId = new Map(rows.map((r) => [r.id, r]));
    const isVisible = (row: PnlRow): boolean => {
      if (!row.parentId) return true;
      const parent = byId.get(row.parentId);
      return Boolean(parent && expanded.has(parent.id) && isVisible(parent));
    };
    return rows.filter(isVisible);
  }, [rows, expanded]);

  const onKey = (e: KeyboardEvent, row: PnlRow, column: Column) => {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      onSelect(row, column);
    }
  };

  return (
    <div className="overflow-x-auto rounded-md border border-border bg-surface shadow-card">
      <table
        className="w-full min-w-[880px] border-separate border-spacing-0 text-body"
        data-testid="financial-table"
      >
        <caption className="sr-only">{caption}</caption>
        <thead className="sticky top-[var(--topbar-height)] z-10">
          <tr className="bg-surface">
            <th
              scope="col"
              className="caption-label sticky start-0 z-10 border-b border-border bg-surface px-5 py-3 text-start text-text-3"
            >
              {t('pnl.label')}
            </th>
            {COLUMNS.map((c) => (
              <th
                key={c}
                scope="col"
                className="caption-label border-b border-border px-4 py-3 text-end whitespace-nowrap text-text-3"
              >
                {tc(`common.${c}`)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {visible.map((row) => {
            const isTotal = row.kind === 'SUBTOTAL';
            const isSystem = row.kind === 'SYSTEM';
            const isOpen = expanded.has(row.id);
            const label = labelOf(row);
            return (
              <tr
                key={row.id}
                data-row={row.id}
                className={cn(
                  'group h-[var(--row-height)]',
                  isTotal ? 'font-semibold' : '',
                  isSystem ? 'bg-warning/8' : 'hover:bg-surface-2',
                )}
              >
                <th
                  scope="row"
                  className={cn(
                    'sticky start-0 z-[1] border-b border-border px-5 text-start whitespace-nowrap',
                    isTotal ? 'font-semibold' : 'font-normal',
                    isTotal
                      ? 'border-t border-t-text-3/50 bg-surface'
                      : 'bg-surface group-hover:bg-surface-2',
                    isSystem ? 'bg-transparent' : '',
                  )}
                  style={{ paddingInlineStart: `${20 + row.level * 20}px` }}
                >
                  <span className="flex items-center gap-1.5">
                    {row.hasChildren ? (
                      <button
                        type="button"
                        onClick={() => onToggle(row.id)}
                        aria-expanded={isOpen}
                        aria-label={
                          isOpen ? t('common.collapseRow', { label }) : t('common.expandRow', { label })
                        }
                        className="grid size-5 place-items-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text"
                      >
                        <ChevronRight
                          className={cn('size-3.5 transition-transform duration-150', isOpen && 'rotate-90')}
                          aria-hidden="true"
                        />
                      </button>
                    ) : (
                      <span className="w-5" aria-hidden="true" />
                    )}
                    <span
                      className={cn(
                        row.level === 0 ? 'text-text' : 'text-text-2',
                        row.kind === 'FAMILY' && 'font-medium text-text',
                      )}
                    >
                      {label}
                    </span>
                  </span>
                </th>
                {COLUMNS.map((c) => {
                  const isVar = c === 'variance' || c === 'variancePct';
                  const isSelected = selected?.rowId === row.id && selected.column === c;
                  const text = cellText(row.figures, c, unit);
                  return (
                    <td
                      key={c}
                      tabIndex={0}
                      onClick={() => onSelect(row, c)}
                      onKeyDown={(e) => onKey(e, row, c)}
                      aria-selected={isSelected || undefined}
                      className={cn(
                        'cursor-pointer border-b border-border px-4 text-end whitespace-nowrap tabular outline-none',
                        isTotal && 'border-t border-t-text-3/50',
                        isVar && row.figures.variance !== 0
                          ? row.figures.favorable
                            ? 'text-positive-text'
                            : 'text-negative'
                          : '',
                        c === 'prior' || c === 'landing' ? 'text-text-2' : '',
                        isSelected
                          ? 'bg-accent-soft ring-2 ring-accent ring-inset'
                          : 'focus-visible:ring-2 focus-visible:ring-focus focus-visible:ring-inset',
                      )}
                    >
                      {c === 'variancePct' ? (
                        text
                      ) : (
                        <Tooltip
                          content={`${formatCents(c === 'variance' ? row.figures.variance : row.figures[c])} MAD`}
                        >
                          <span>{text}</span>
                        </Tooltip>
                      )}
                    </td>
                  );
                })}
              </tr>
            );
          })}
        </tbody>
        {footer ? (
          <tfoot>
            <tr>
              <td colSpan={COLUMNS.length + 1} className="px-5 py-3">
                {footer}
              </td>
            </tr>
          </tfoot>
        ) : null}
      </table>
    </div>
  );
}
