import type { TreasuryPlanView } from '@/backend/generated/TreasuryPlanView';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { columnLabel, PAYMENTS, RECEIPTS } from './format';

const CELL = 'px-2 py-2 text-end tabular whitespace-nowrap';
const MINUS = '−';

/** Receipts, payments, net flow and closing cash of each column. */
export function PlanTable(props: { view: TreasuryPlanView; currency: string }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const { view } = props;
  const line = (key: string) => view.lines.find((l) => l.key === key);
  const money = (cents: number) =>
    cents === 0 ? '—' : `${cents < 0 ? MINUS : ''}${formatAmount(Math.abs(cents), unit)}`;
  // A manual line is shown once something is entered in it.
  const shown = (keys: readonly string[]) =>
    keys.filter((k) => {
      const l = line(k);
      return l !== undefined && (!l.manual || l.values.some((v) => v !== 0));
    });
  const row = (key: string, kind: 'flow' | 'total' | 'cash') => {
    const l = line(key);
    if (!l) return null;
    const strong = kind !== 'flow';
    return (
      <tr
        key={key}
        className={`border-t ${strong ? 'border-rule-strong font-semibold' : 'border-border'} hover:bg-surface-2`}
        data-testid={`tp-line-${key}`}
      >
        <th
          scope="row"
          className="sticky start-0 min-w-40 bg-surface md:min-w-56 px-3 py-2 text-start font-medium"
        >
          {tc(`treasuryPlan.lines.${key}`)}
          {l.manual ? (
            <span className="ms-2 text-caption text-text-3">{t('treasuryPlan.table.entered')}</span>
          ) : null}
        </th>
        {l.values.map((v, i) => (
          <td
            key={view.columns[i]?.key ?? i}
            className={`${CELL} ${v < 0 && kind === 'cash' ? 'text-negative-text' : ''}`}
          >
            {money(v)}
          </td>
        ))}
        <td className={`${CELL} border-s border-border`}>
          {kind === 'cash' ? money(l.values[l.values.length - 1] ?? 0) : money(l.total)}
        </td>
      </tr>
    );
  };
  const section = (label: string) => (
    <tr className="border-t border-border bg-surface-2">
      <th
        scope="rowgroup"
        colSpan={view.columns.length + 2}
        className="px-3 py-1.5 text-start caption-label text-text-2"
      >
        {label}
      </th>
    </tr>
  );
  return (
    <ChartFrame
      title={t('treasuryPlan.table.title')}
      subtitle={t('treasuryPlan.table.subtitle', { currency: props.currency })}
      source={t('treasuryPlan.table.source', { sources: view.sourcesUsed.join(', ') || '—' })}
      figure={t('treasury.figure', { n: 2 })}
      titleId="tp-table-title"
    >
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full text-small" data-testid="tp-table">
          <caption className="sr-only">{t('treasuryPlan.table.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="sticky start-0 bg-surface px-3 py-2 text-start font-medium">
                {t('treasuryPlan.table.heading')}
              </th>
              {view.columns.map((c) => (
                <th key={c.key} scope="col" className="px-3 py-2 text-end font-medium whitespace-nowrap">
                  {columnLabel(c)}
                </th>
              ))}
              <th scope="col" className="border-s border-border px-3 py-2 text-end font-medium">
                {t('treasuryPlan.table.total')}
              </th>
            </tr>
          </thead>
          <tbody>
            <tr className="border-t border-border" data-testid="tp-line-openingCash">
              <th scope="row" className="sticky start-0 bg-surface px-3 py-2 text-start font-medium">
                {t('treasuryPlan.lines.openingCash')}
              </th>
              <td className={CELL}>{money(view.openingCash)}</td>
              <td colSpan={view.columns.length} />
            </tr>
            {section(t('treasuryPlan.table.receipts'))}
            {shown(RECEIPTS).map((k) => row(k, 'flow'))}
            {section(t('treasuryPlan.table.payments'))}
            {shown(PAYMENTS).map((k) => row(k, 'flow'))}
            {row('netFlow', 'total')}
            {row('closingCash', 'cash')}
          </tbody>
        </table>
      </div>
    </ChartFrame>
  );
}
