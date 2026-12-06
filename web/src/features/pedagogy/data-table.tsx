import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

export interface Column<R> {
  key: string;
  label: string;
  /** Numbers are right-aligned with tabular figures. */
  numeric?: boolean;
  /** Hidden below the `sm` breakpoint (mobile keeps the essentials). */
  secondary?: boolean;
  cell: (row: R) => ReactNode;
}

interface DataTableProps<R> {
  columns: Column<R>[];
  rows: R[];
  rowKey: (row: R) => string;
  /** Total row, styled in bold. */
  total?: R | undefined;
  testId?: string;
  minWidth?: number;
}

/** Table of the pedagogy screen: first column as row header, totals in bold. */
export function DataTable<R>({ columns, rows, rowKey, total, testId, minWidth = 560 }: DataTableProps<R>) {
  const cellClass = (c: Column<R>) =>
    cn(
      'px-2 py-2 first:ps-0 last:pe-0',
      c.numeric ? 'text-end tabular' : 'text-start',
      c.secondary && 'hidden sm:table-cell',
    );
  const row = (r: R, key: string, bold: boolean) => (
    <tr
      key={key}
      className={cn('border-b border-border last:border-0', bold && 'bg-surface-2/60 font-semibold')}
    >
      {columns.map((c, i) =>
        i === 0 ? (
          <th key={c.key} scope="row" className={cn(cellClass(c), !bold && 'font-normal')}>
            {c.cell(r)}
          </th>
        ) : (
          <td key={c.key} className={cellClass(c)}>
            {c.cell(r)}
          </td>
        ),
      )}
    </tr>
  );
  return (
    // Focusable so that a keyboard user can scroll it (axe scrollable-region-focusable).
    <div className="scroll-region overflow-x-auto" data-testid={testId} tabIndex={0}>
      <table className="w-full text-small" style={{ minWidth }}>
        <thead>
          <tr className="border-b border-border text-text-3">
            {columns.map((c) => (
              <th key={c.key} scope="col" className={cn('caption-label', cellClass(c))}>
                {c.label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => row(r, rowKey(r), false))}
          {total ? row(total, '__total', true) : null}
        </tbody>
      </table>
    </div>
  );
}
