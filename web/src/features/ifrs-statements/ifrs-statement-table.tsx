import type { IfrsLine } from '@/backend/generated/IfrsLine';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

export type IfrsStatementId = 'ASSETS' | 'EQUITY_LIABILITIES' | 'INCOME' | 'OCI' | 'FLOWS';

const CELL = 'px-2 py-2 text-end tabular whitespace-nowrap sm:px-3';

/** Rows shown: a dedicated line only when N or N-1 has an amount. */
export function visibleRows(rows: IfrsLine[]) {
  return rows.filter((r) => !r.optional || r.cents !== 0 || (r.previous ?? 0) !== 0);
}

/**
 * One IFRS statement (IAS 1): sections, lines, subtotals and totals, N and
 * N-1 (N only for the cash flows, `single`).
 */
export function IfrsStatementTable(props: {
  id: IfrsStatementId;
  rows: IfrsLine[];
  caption: string;
  single?: boolean;
}) {
  const cols = props.single ? 2 : 3;
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const amount = (cents: number | null) => (cents === null || cents === 0 ? '—' : formatAmount(cents, unit));
  return (
    <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
      <table className="w-full table-fixed text-small" data-testid={`is-table-${props.id}`}>
        <caption className="sr-only">{props.caption}</caption>
        <colgroup>
          <col />
          <col className="w-24 sm:w-36" />
          {props.single ? null : <col className="w-24 sm:w-36" />}
        </colgroup>
        <thead className="text-caption text-text-3">
          <tr>
            <th scope="col" className="px-3 py-2 text-start font-medium">
              {t('ifrsStatements.table.heading')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium text-text">
              {t('ifrsStatements.table.n')}
            </th>
            {props.single ? null : (
              <th scope="col" className="px-3 py-2 text-end font-medium">
                {t('ifrsStatements.table.previous')}
              </th>
            )}
          </tr>
        </thead>
        <tbody>
          {visibleRows(props.rows).map((r) => {
            const label = tc(`ifrsStatements.rows.${r.key}`);
            const testId = `is-row-${props.id}-${r.key}`;
            if (r.level === 'SECTION')
              return (
                <tr key={r.key} data-testid={testId} className="border-t border-border">
                  <th
                    scope="colgroup"
                    colSpan={cols}
                    className="px-3 pb-1 pt-4 text-start text-caption font-semibold uppercase tracking-wide text-text-2"
                  >
                    {label}
                  </th>
                </tr>
              );
            const cls =
              r.level === 'TOTAL'
                ? 'border-t-2 border-border bg-surface-2 font-semibold'
                : r.level === 'SUBTOTAL'
                  ? 'border-t border-border bg-surface-2/60 font-medium'
                  : r.optional
                    ? 'border-t border-border bg-warning/5'
                    : 'border-t border-border hover:bg-surface-2';
            return (
              <tr key={r.key} data-testid={testId} className={cls}>
                <th
                  scope="row"
                  className={`px-3 py-2 text-start ${r.level === 'LINE' ? 'ps-5 font-normal sm:ps-6' : ''}`}
                >
                  {label}
                </th>
                <td className={`${CELL} font-semibold`}>{amount(r.cents)}</td>
                {props.single ? null : <td className={`${CELL} text-text-2`}>{amount(r.previous)}</td>}
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
