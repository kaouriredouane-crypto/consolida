import { Plus, Trash2 } from 'lucide-react';
import type { CalendarMonth } from '@/backend/generated/CalendarMonth';
import type { Parity } from '@/backend/generated/Parity';
import { Button } from '@/components/ui/button';
import { Input, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { ScaledInput } from './scaled-input';

const MONTH = /^\d{4}-(0[1-9]|1[0-2])$/;

/** Month after `AAAA-MM` (calendar step, not a budget figure). */
export function nextMonth(month: string): string {
  if (!MONTH.test(month)) return '';
  const y = Number(month.slice(0, 4));
  const m = Number(month.slice(5));
  return m === 12 ? `${y + 1}-01` : `${y}-${String(m + 1).padStart(2, '0')}`;
}

interface Props {
  rows: CalendarMonth[];
  disabled: boolean;
  onChange: (rows: CalendarMonth[]) => void;
}

/** Teaching calendar of the nominative method (`PARAMETRES!C39:N45`). */
export function TeachingCalendarEditor({ rows, disabled, onChange }: Props) {
  const { t, tc } = useCodeT();
  const col = (k: string) => tc(`pedagogy.edit.calendar.cols.${k}`);
  const set = (i: number, c: CalendarMonth) => onChange(rows.map((r, k) => (k === i ? c : r)));
  const last = rows[rows.length - 1];
  return (
    <div className="flex flex-col gap-3" data-testid="hyp-calendar">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-caption text-text-3">{t('pedagogy.edit.calendar.help')}</p>
        <Button
          variant="secondary"
          size="sm"
          disabled={disabled || rows.length >= 24}
          data-testid="hyp-calendar-add"
          onClick={() =>
            onChange([
              ...rows,
              { month: last ? nextMonth(last.month) : '', weeks: 0, parity: 'NONE', internshipWeightPpm: 0 },
            ])
          }
        >
          <Plus aria-hidden="true" />
          {t('pedagogy.edit.calendar.add')}
        </Button>
      </div>
      <div className="relative overflow-x-auto">
        <table className="w-full min-w-[600px] max-w-3xl text-small">
          <thead className="text-caption uppercase tracking-wide text-text-3">
            <tr>
              {['month', 'weeks', 'parity', 'internship'].map((k) => (
                <th key={k} className="px-2 py-2 text-start font-medium first:ps-0">
                  {col(k)}
                </th>
              ))}
              <th className="py-2 ps-2">
                <span className="sr-only">{t('pedagogy.edit.calendar.remove')}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((c, i) => (
              <tr key={i} className="border-t border-border" data-testid={`hyp-month-${i}`}>
                <td className="py-1.5 pe-2">
                  <Input
                    value={c.month}
                    maxLength={7}
                    placeholder={t('common.monthFormat')}
                    disabled={disabled}
                    invalid={!MONTH.test(c.month)}
                    aria-label={`${col('month')} — #${i + 1}`}
                    className="h-8 w-28 tabular"
                    onChange={(e) => set(i, { ...c, month: e.target.value.trim() })}
                  />
                </td>
                <td className="px-2 py-1.5">
                  <ScaledInput
                    value={c.weeks}
                    unit="count"
                    label={`${col('weeks')} — ${c.month}`}
                    disabled={disabled}
                    className="w-20"
                    onChange={(v) => set(i, { ...c, weeks: v })}
                  />
                </td>
                <td className="px-2 py-1.5">
                  <Select
                    value={c.parity}
                    disabled={disabled}
                    aria-label={`${col('parity')} — ${c.month}`}
                    className="h-8 w-40"
                    onChange={(e) => set(i, { ...c, parity: e.target.value as Parity })}
                  >
                    {(['ODD', 'EVEN', 'NONE'] as const).map((p) => (
                      <option key={p} value={p}>
                        {tc(`pedagogy.edit.calendar.parity.${p}`)}
                      </option>
                    ))}
                  </Select>
                </td>
                <td className="px-2 py-1.5">
                  <ScaledInput
                    value={c.internshipWeightPpm}
                    unit="ratio"
                    label={`${col('internship')} — ${c.month}`}
                    disabled={disabled}
                    className="w-20"
                    onChange={(v) => set(i, { ...c, internshipWeightPpm: v })}
                  />
                </td>
                <td className="py-1.5 ps-2 text-end">
                  <Button
                    variant="ghost"
                    size="icon"
                    disabled={disabled}
                    aria-label={`${t('pedagogy.edit.calendar.remove')} — ${c.month}`}
                    onClick={() => onChange(rows.filter((_, k) => k !== i))}
                  >
                    <Trash2 aria-hidden="true" />
                  </Button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
