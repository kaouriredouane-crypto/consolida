import type { BalanceRow } from '@/backend/generated/BalanceRow';
import type { BalanceRowKind } from '@/backend/generated/BalanceRowKind';
import type { BalanceView } from '@/backend/generated/BalanceView';
import { formatAmount, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

export interface DrillTarget {
  kind: BalanceRowKind;
  code: string;
  entity: string | null;
  label: string;
}

const show = (unit: Unit) => (cents: number) => (cents === 0 ? '—' : formatAmount(cents, unit));
const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';

/** One line: entity columns, aggregate, eliminations, consolidated. */
function Line(props: {
  row: BalanceRow;
  label: string;
  entities: string[];
  tone?: 'class' | 'special' | 'total';
  amount: (cents: number) => string;
  onDrill?: (t: DrillTarget) => void;
}) {
  const { row, label, onDrill, tone, amount } = props;
  const drill = (entity: string | null, cents: number, text: string) =>
    onDrill && cents !== 0 && row.kind !== 'TRANSLATION' ? (
      <button
        type="button"
        className="rounded-sm underline-offset-2 hover:underline focus-visible:outline-2 focus-visible:outline-accent"
        onClick={() => onDrill({ kind: row.kind, code: row.code, entity, label })}
      >
        {text}
      </button>
    ) : (
      text
    );
  const cls =
    tone === 'total'
      ? 'border-t-2 border-border bg-surface-2 font-semibold'
      : tone === 'class'
        ? 'border-t border-border bg-surface-2/60 font-medium'
        : tone === 'special'
          ? 'border-t border-border bg-warning/5'
          : 'border-t border-border hover:bg-surface-2';
  return (
    <tr
      className={cls}
      data-testid={`bal-row-${row.kind}-${row.code || 'x'}${tone === 'class' ? '-class' : ''}`}
    >
      <th scope="row" className="min-w-64 px-3 py-2 text-start font-normal">
        {row.code ? <span className="tabular text-text-3">{row.code}</span> : null}{' '}
        <span className={tone ? 'font-medium text-text' : 'text-text'}>{label}</span>
      </th>
      {row.entities.map((c, i) => (
        <td key={props.entities[i]} className={`${CELL} text-text-2`}>
          {drill(props.entities[i] ?? null, c, amount(c))}
        </td>
      ))}
      <td className={CELL}>{drill(null, row.aggregate, amount(row.aggregate))}</td>
      <td className={`${CELL} text-text-2`}>{amount(row.eliminations)}</td>
      <td className={`${CELL} font-semibold`}>{amount(row.consolidated)}</td>
    </tr>
  );
}

/** Consolidated balance by class, with subtotals and the dedicated lines. */
export function BalanceTable({ view, onDrill }: { view: BalanceView; onDrill: (t: DrillTarget) => void }) {
  const { t, tc, i18n } = useCodeT();
  const en = i18n.language === 'en';
  const entities = view.entities.map((e) => e.code);
  const amount = show(useFilters((s) => s.unit));
  const label = (r: BalanceRow) =>
    r.kind === 'ACCOUNT' ? (en ? r.labelEn : r.labelFr) || r.code : tc(`balance.rows.${r.kind}`);
  const accounts = view.rows.filter((r) => r.kind === 'ACCOUNT');
  const special = view.rows.filter((r) => r.kind !== 'ACCOUNT');
  const classes = view.classes.filter((c) => c.kind === 'ACCOUNT');
  return (
    <div
      tabIndex={0}
      className="scroll-region overflow-x-auto rounded-md border border-border bg-surface shadow-card"
    >
      <table className="w-full min-w-[56rem] text-small" data-testid="bal-table">
        <caption className="sr-only">{t('balance.table.caption', { version: view.version })}</caption>
        <thead className="text-caption text-text-3">
          <tr>
            <th scope="col" className="px-3 py-2 text-start font-medium">
              {t('balance.table.account')}
            </th>
            {view.entities.map((e) => (
              <th key={e.code} scope="col" className="px-3 py-2 text-end font-medium" title={e.name}>
                {e.code}
              </th>
            ))}
            <th scope="col" className="px-3 py-2 text-end font-medium">
              {t('balance.table.aggregate')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium">
              {t('balance.table.eliminations')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium text-text">
              {t('balance.table.consolidated')}
            </th>
          </tr>
        </thead>
        <tbody>
          {classes.map((c) => {
            const members = accounts.filter((r) => r.code.startsWith(c.code) && r.code !== c.code);
            return [
              <Line
                key={`class-${c.code}`}
                row={c}
                label={label(c)}
                entities={entities}
                amount={amount}
                tone="class"
                onDrill={onDrill}
              />,
              ...members.map((r) => (
                <Line
                  key={r.code}
                  row={r}
                  label={label(r)}
                  entities={entities}
                  amount={amount}
                  onDrill={onDrill}
                />
              )),
            ];
          })}
          {special.map((r) => (
            <Line
              key={r.kind}
              row={r}
              label={label(r)}
              entities={entities}
              amount={amount}
              tone="special"
              onDrill={onDrill}
            />
          ))}
          <Line
            row={view.total}
            label={t('balance.table.total')}
            entities={entities}
            amount={amount}
            tone="total"
          />
        </tbody>
      </table>
    </div>
  );
}
