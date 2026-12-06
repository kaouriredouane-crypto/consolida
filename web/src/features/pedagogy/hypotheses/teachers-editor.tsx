import type { Teacher } from '@/backend/generated/Teacher';
import { useCodeT } from '@/lib/i18n-helpers';
import { ScaledInput } from './scaled-input';

interface Props {
  rows: Teacher[];
  disabled: boolean;
  onChange: (index: number, row: Teacher) => void;
}

/** Teachers by code (names are not kept): salary and hourly rate. */
export function TeachersEditor({ rows, disabled, onChange }: Props) {
  const { t, tc } = useCodeT();
  const col = (k: string) => tc(`pedagogy.export.cols.${k}`);
  return (
    <div tabIndex={0} className="scroll-region overflow-x-auto">
      <table className="w-full min-w-[640px] text-small" data-testid="hyp-teachers">
        <thead className="text-caption uppercase tracking-wide text-text-3">
          <tr>
            {['teacher', 'status', 'grade', 'monthly', 'hourly'].map((k) => (
              <th key={k} className="py-2 px-2 text-left font-medium first:pl-0 last:text-right">
                {col(k)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((r, i) => (
            <tr key={r.code} className="border-t border-border">
              <td className="py-1.5 pr-2 tabular">{r.code}</td>
              <td className="py-1.5 px-2 text-text-2">{tc(`pedagogy.edit.status.${r.status}`)}</td>
              <td className="py-1.5 px-2 text-text-2">{r.grade}</td>
              <td className="py-1.5 px-2">
                <ScaledInput
                  value={r.monthlyCents}
                  unit="money"
                  label={`${col('monthly')} — ${r.code}`}
                  disabled={disabled}
                  onChange={(v) => onChange(i, { ...r, monthlyCents: v })}
                />
              </td>
              <td className="py-1.5 pl-2 text-right">
                <ScaledInput
                  value={r.hourlyCents ?? 0}
                  unit="money"
                  label={`${col('hourly')} — ${r.code}`}
                  disabled={disabled}
                  onChange={(v) => onChange(i, { ...r, hourlyCents: v === 0 ? null : v })}
                />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {rows.length === 0 ? (
        <p className="py-4 text-small text-text-3">{t('pedagogy.edit.noTeacher')}</p>
      ) : null}
    </div>
  );
}
