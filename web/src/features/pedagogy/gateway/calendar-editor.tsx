import type { GatewayMonth } from '@/backend/generated/GatewayMonth';
import { formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

type Column = 's1' | 's2' | 'annual';

interface Props {
  months: GatewayMonth[];
  /** Statistical method: S1 and S2 columns; nominative: the year only. */
  semesters: boolean;
  disabled: boolean;
  onChange: (months: GatewayMonth[]) => void;
}

/** Weights of each month (e.g. teaching weeks): the core spreads by them. */
export function CalendarEditor({ months, semesters, disabled, onChange }: Props) {
  const { t, tc, locale } = useCodeT();
  const columns: Column[] = semesters ? ['s1', 's2', 'annual'] : ['annual'];
  const set = (i: number, col: Column, raw: string) => {
    const value = Math.max(0, Math.min(10_000, Math.trunc(Number(raw) || 0)));
    onChange(months.map((m, k) => (k === i ? { ...m, [col]: value } : m)));
  };
  return (
    <div tabIndex={0} className="scroll-region overflow-x-auto">
      <table className="w-full text-small" data-testid="gateway-calendar">
        <thead className="text-caption uppercase tracking-wide text-text-3">
          <tr>
            <th className="py-2 pr-3 text-left font-medium">{t('pedagogy.bridge.month')}</th>
            {columns.map((c) => (
              <th key={c} className="py-2 pl-2 text-right font-medium">
                {tc(`pedagogy.bridge.columns.${c}`)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {months.map((m, i) => (
            <tr key={m.month} className="border-t border-border">
              <td className="py-1 pr-2 capitalize">{formatPeriod(m.month, locale, 'short')}</td>
              {columns.map((c) => (
                <td key={c} className="py-1 pl-2 text-right">
                  <input
                    type="number"
                    inputMode="numeric"
                    min={0}
                    max={10000}
                    value={m[c]}
                    disabled={disabled}
                    onChange={(e) => set(i, c, e.target.value)}
                    aria-label={`${tc(`pedagogy.bridge.columns.${c}`)} — ${formatPeriod(m.month, locale, 'long')}`}
                    className="h-8 w-14 sm:w-16 rounded-sm border border-border bg-surface px-2 text-right tabular hover:border-text-3 focus-visible:border-accent disabled:opacity-60"
                  />
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
