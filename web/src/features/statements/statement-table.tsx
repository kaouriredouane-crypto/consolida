import type { CgncStatement } from '@/backend/generated/CgncStatement';
import type { StatementLine } from '@/backend/generated/StatementLine';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

export interface StatementTarget {
  statement: CgncStatement;
  key: string;
  previous: boolean;
  label: string;
}

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';

/** Rows shown: a dedicated line only when N or N-1 has an amount. */
export function visible(rows: StatementLine[]) {
  return rows.filter((r) => !r.optional || r.net !== 0 || (r.previous ?? 0) !== 0);
}

/** One CGNC statement: sections, lines, subtotals, totals, N and N-1. */
export function StatementTable(props: {
  statement: CgncStatement;
  rows: StatementLine[];
  caption: string;
  /** Opens the source lines of an amount; without it, amounts are plain text. */
  onDrill?: (t: StatementTarget) => void;
}) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const assets = props.statement === 'ASSETS';
  const columns = assets ? 5 : 3;
  const amount = (cents: number | null) => (cents === null || cents === 0 ? '—' : formatAmount(cents, unit));
  const cell = (r: StatementLine, label: string, cents: number | null, previous: boolean) =>
    props.onDrill && r.level === 'LINE' && cents !== null && cents !== 0 && r.key !== 'translation' ? (
      <button
        type="button"
        className="rounded-sm underline-offset-2 hover:underline focus-visible:outline-2 focus-visible:outline-accent"
        onClick={() => props.onDrill?.({ statement: props.statement, key: r.key, previous, label })}
      >
        {amount(cents)}
      </button>
    ) : (
      amount(cents)
    );
  return (
    <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
      <table
        className={`w-full text-small ${assets ? 'min-w-[44rem]' : 'min-w-[32rem]'}`}
        data-testid={`st-table-${props.statement}`}
      >
        <caption className="sr-only">{props.caption}</caption>
        <thead className="text-caption text-text-3">
          <tr>
            <th scope="col" className="px-3 py-2 text-start font-medium">
              {t('statements.table.heading')}
            </th>
            {assets ? (
              <>
                <th scope="col" className="px-3 py-2 text-end font-medium">
                  {t('statements.table.gross')}
                </th>
                <th scope="col" className="px-3 py-2 text-end font-medium">
                  {t('statements.table.depreciation')}
                </th>
              </>
            ) : null}
            <th scope="col" className="px-3 py-2 text-end font-medium text-text">
              {t(assets ? 'statements.table.netN' : 'statements.table.n')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium">
              {t(assets ? 'statements.table.netPrevious' : 'statements.table.previous')}
            </th>
          </tr>
        </thead>
        <tbody>
          {visible(props.rows).map((r) => {
            const label = tc(`statements.rows.${r.key}`);
            const testId = `st-row-${props.statement}-${r.key}`;
            if (r.level === 'SECTION')
              return (
                <tr key={r.key} data-testid={testId} className="border-t border-border">
                  <th
                    scope="colgroup"
                    colSpan={columns}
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
                  className={`min-w-56 px-3 py-2 text-start ${r.level === 'LINE' ? 'ps-6 font-normal' : ''}`}
                >
                  {label}
                </th>
                {assets ? (
                  <>
                    <td className={`${CELL} text-text-2`}>{amount(r.gross)}</td>
                    <td className={`${CELL} text-text-2`}>{amount(r.depreciation)}</td>
                  </>
                ) : null}
                <td className={`${CELL} font-semibold`}>{cell(r, label, r.net, false)}</td>
                <td className={`${CELL} text-text-2`}>{cell(r, label, r.previous, true)}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
