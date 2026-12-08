import type { BudgetLine } from '@/backend/generated/BudgetLine';
import type { GlobalBudgetRow } from '@/backend/generated/GlobalBudgetRow';
import { ScaledInput } from '@/features/pedagogy/hypotheses/scaled-input';
import { formatCents } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  row: GlobalBudgetRow;
  line: BudgetLine | undefined;
  months: string[];
  disabled: boolean;
  onMonth: (index: number, cents: number) => void;
}

/** Month by month: the entry (editable), the locked amounts and the reference. */
export function MonthDetail({ row, line, months, disabled, onMonth }: Props) {
  const { t, locale } = useCodeT();
  const label = (m: string) => {
    const [y, mo] = m.split('-').map(Number);
    return new Intl.DateTimeFormat(locale, { month: 'short', year: '2-digit' }).format(
      new Date(Date.UTC(y ?? 2000, (mo ?? 1) - 1, 1)),
    );
  };
  const locked = row.pedagogy.map((p, i) => p + (row.imported[i] ?? 0));
  const hasLocked = locked.some((v) => v !== 0);
  return (
    <div className="overflow-x-auto py-3" data-testid={`gb-months-${row.account}`}>
      <table className="w-full text-small">
        <thead>
          <tr className="text-caption text-text-3">
            <th scope="col" className="sticky start-0 bg-surface-2 pe-3 text-start font-medium">
              {t('globalBudget.months.title')}
            </th>
            {months.map((m) => (
              <th key={m} scope="col" className="px-1 text-end font-medium">
                {label(m)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          <tr>
            <th scope="row" className="sticky start-0 bg-surface-2 pe-3 text-start font-medium text-text">
              {t('globalBudget.months.entry')}
            </th>
            {months.map((m, i) => (
              <td key={m} className="px-1 py-1 text-end">
                <ScaledInput
                  value={line?.months[i] ?? 0}
                  unit="money"
                  negative
                  label={`${t('globalBudget.months.entry')} — ${row.account} — ${label(m)}`}
                  disabled={disabled}
                  onChange={(v) => onMonth(i, v)}
                  className="w-24"
                  testId={`gb-month-${row.account}-${i}`}
                />
              </td>
            ))}
          </tr>
          {hasLocked ? (
            <tr className="text-text-2">
              <th scope="row" className="sticky start-0 bg-surface-2 pe-3 text-start font-normal">
                {t('globalBudget.months.locked')}
              </th>
              {locked.map((v, i) => (
                <td key={months[i]} className="px-1 py-1 text-end tabular">
                  {formatCents(v, { decimals: false })}
                </td>
              ))}
            </tr>
          ) : null}
          <tr className="text-text-3">
            <th scope="row" className="sticky start-0 bg-surface-2 pe-3 text-start font-normal">
              {t('globalBudget.months.reference')}
            </th>
            {row.reference.map((v, i) => (
              <td key={months[i]} className="px-1 py-1 text-end tabular">
                {formatCents(v, { decimals: false })}
              </td>
            ))}
          </tr>
        </tbody>
      </table>
      <p className="mt-2 text-caption text-text-3">{t('globalBudget.months.help')}</p>
    </div>
  );
}
