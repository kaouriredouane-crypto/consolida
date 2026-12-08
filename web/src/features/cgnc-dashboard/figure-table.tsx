import type { CgncFigure } from '@/backend/generated/CgncFigure';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { signedAmount } from './format';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';

export interface FigureTarget {
  key: string;
  previous: boolean;
  label: string;
}

/** Figures N, N-1 and change: ESG or balance-sheet structure. */
export function FigureTable(props: {
  rows: CgncFigure[];
  /** i18n prefix of the row labels. */
  prefix: string;
  caption: string;
  testId: string;
  onDrill?: (t: FigureTarget) => void;
}) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const amount = (cents: number | null) => (cents === null || cents === 0 ? '—' : formatAmount(cents, unit));
  const cell = (r: CgncFigure, label: string, cents: number | null, previous: boolean) =>
    r.drill && props.onDrill && cents !== null && cents !== 0 ? (
      <button
        type="button"
        className="rounded-sm underline-offset-2 hover:underline focus-visible:outline-2 focus-visible:outline-accent"
        onClick={() => props.onDrill?.({ key: r.key, previous, label })}
      >
        {amount(cents)}
      </button>
    ) : (
      amount(cents)
    );
  return (
    <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
      <table className="w-full min-w-[30rem] text-small" data-testid={props.testId}>
        <caption className="sr-only">{props.caption}</caption>
        <thead className="text-caption text-text-3">
          <tr>
            <th scope="col" className="px-3 py-2 text-start font-medium">
              {t('cgncDashboard.table.heading')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium text-text">
              {t('cgncDashboard.table.n')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium">
              {t('cgncDashboard.table.previous')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium">
              {t('cgncDashboard.table.delta')}
            </th>
          </tr>
        </thead>
        <tbody>
          {props.rows.map((r) => {
            const label = tc(`${props.prefix}.${r.key}`);
            const cls =
              r.level === 'TOTAL'
                ? 'border-t-2 border-border bg-surface-2 font-semibold'
                : r.level === 'SUBTOTAL'
                  ? 'border-t border-border bg-surface-2/60 font-medium'
                  : 'border-t border-border hover:bg-surface-2';
            return (
              <tr key={r.key} className={cls} data-testid={`${props.testId}-${r.key}`}>
                <th
                  scope="row"
                  className={`min-w-56 px-3 py-2 text-start ${r.level === 'LINE' ? 'ps-6 font-normal' : ''}`}
                >
                  {label}
                </th>
                <td className={`${CELL} font-semibold`}>{cell(r, label, r.value, false)}</td>
                <td className={`${CELL} text-text-2`}>{cell(r, label, r.previous, true)}</td>
                <td className={`${CELL} text-text-2`}>
                  {r.delta === null || r.delta === 0 ? '—' : signedAmount(r.delta, unit)}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
