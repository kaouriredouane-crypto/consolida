import type { IfrsEquityRow } from '@/backend/generated/IfrsEquityRow';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

/** Columns of the statement of changes in equity, in the order of `values`. */
export const EQUITY_COLUMNS = [
  'capital',
  'reserves',
  'translation',
  'group',
  'nonControlling',
  'total',
] as const;

const CELL = 'px-2 py-2 text-end tabular whitespace-nowrap sm:px-3';

/** Rows shown: a dedicated line only when one of its amounts is not zero. */
export function visibleEquityRows(rows: IfrsEquityRow[]) {
  return rows.filter((r) => !r.optional || r.values.some((v) => v !== 0));
}

/** Statement of changes in equity (IAS 1 §106): one row per movement, one column per component. */
export function EquityTable({
  rows,
  caption,
  id = 'EQUITY',
}: {
  rows: IfrsEquityRow[];
  caption: string;
  id?: 'EQUITY' | 'EQUITY_PREVIOUS';
}) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const amount = (cents: number) => (cents === 0 ? '—' : formatAmount(cents, unit));
  return (
    <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
      <table className="w-full min-w-[52rem] text-small" data-testid={`is-table-${id}`}>
        <caption className="sr-only">{caption}</caption>
        <thead className="text-caption text-text-3">
          <tr>
            <th scope="col" className="px-3 py-2 text-start font-medium">
              {t('ifrsStatements.table.heading')}
            </th>
            {EQUITY_COLUMNS.map((c) => (
              <th
                key={c}
                scope="col"
                className={`px-2 py-2 text-end font-medium sm:px-3 ${c === 'total' ? 'text-text' : ''}`}
              >
                {t(`ifrsStatements.equity.columns.${c}`)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {visibleEquityRows(rows).map((r) => {
            const cls =
              r.level === 'TOTAL'
                ? 'border-t-2 border-border bg-surface-2 font-semibold'
                : r.level === 'SUBTOTAL'
                  ? 'border-t border-border bg-surface-2/60 font-medium'
                  : 'border-t border-border hover:bg-surface-2';
            return (
              <tr key={r.key} data-testid={`is-row-${id}-${r.key}`} className={cls}>
                <th
                  scope="row"
                  className={`px-3 py-2 text-start ${r.level === 'LINE' ? 'ps-5 font-normal sm:ps-6' : ''}`}
                >
                  {tc(`ifrsStatements.equity.rows.${r.key}`)}
                </th>
                {r.values.map((v, i) => (
                  <td
                    key={EQUITY_COLUMNS[i]}
                    className={`${CELL} ${i === 3 || i === 5 ? 'font-semibold' : 'text-text-2'}`}
                  >
                    {amount(v)}
                  </td>
                ))}
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
