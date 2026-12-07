import { Plus, Trash2 } from 'lucide-react';
import type { RateRow } from '@/backend/generated/RateRow';
import type { StatProgram } from '@/backend/generated/StatProgram';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { ScaledInput } from './scaled-input';

const KINDS = ['cm', 'td', 'tp'] as const;

interface Props {
  rows: RateRow[];
  programs: StatProgram[];
  disabled: boolean;
  onChange: (rows: RateRow[]) => void;
}

/**
 * Vacataire rate grid (EX-PE30): grade × attachment × nature, « Non
 * autorisé » possible, and the weight of each grade by program.
 */
export function RatesEditor({ rows, programs, disabled, onChange }: Props) {
  const { t, tc } = useCodeT();
  const col = (k: string) => tc(`pedagogy.edit.rates.cols.${k}`);
  const set = (i: number, row: RateRow) => onChange(rows.map((r, k) => (k === i ? row : r)));
  const name = (r: RateRow, i: number) => r.grade || `#${i + 1}`;
  return (
    <div className="flex flex-col gap-3" data-testid="hyp-rates">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-caption text-text-3">{t('pedagogy.edit.rates.help')}</p>
        <Button
          variant="secondary"
          size="sm"
          disabled={disabled}
          data-testid="hyp-rates-add"
          onClick={() =>
            onChange([
              ...rows,
              {
                grade: '',
                attachment: '',
                cm: null,
                td: null,
                tp: null,
                weights: Object.fromEntries(programs.map((p) => [p.code, 0])),
              },
            ])
          }
        >
          <Plus aria-hidden="true" />
          {t('pedagogy.edit.rates.add')}
        </Button>
      </div>
      <div className="relative overflow-x-auto">
        <table className="w-full min-w-[900px] text-small">
          <thead className="text-caption uppercase tracking-wide text-text-3">
            <tr>
              <th className="py-2 pe-2 text-start font-medium">{col('grade')}</th>
              <th className="px-2 py-2 text-start font-medium">{col('attachment')}</th>
              {KINDS.map((k) => (
                <th key={k} className="px-2 py-2 text-start font-medium">
                  {col(k)}
                </th>
              ))}
              {programs.map((p) => (
                <th key={p.code} className="px-2 py-2 text-start font-medium">
                  {t('pedagogy.edit.rates.weight', { program: p.code })}
                </th>
              ))}
              <th className="py-2 ps-2">
                <span className="sr-only">{t('pedagogy.edit.rates.remove')}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r, i) => (
              <tr key={i} className="border-t border-border" data-testid={`hyp-rate-${i}`}>
                <td className="py-1.5 pe-2">
                  <Input
                    value={r.grade}
                    maxLength={200}
                    disabled={disabled}
                    aria-label={`${col('grade')} — #${i + 1}`}
                    className="h-8 w-40"
                    onChange={(e) => set(i, { ...r, grade: e.target.value })}
                  />
                </td>
                <td className="px-2 py-1.5">
                  <Input
                    value={r.attachment}
                    maxLength={200}
                    disabled={disabled}
                    aria-label={`${col('attachment')} — ${name(r, i)}`}
                    className="h-8 w-32"
                    onChange={(e) => set(i, { ...r, attachment: e.target.value })}
                  />
                </td>
                {KINDS.map((k) => {
                  const value = r[k];
                  return (
                    <td key={k} className="px-2 py-1.5">
                      <div className="flex items-center gap-2">
                        <ScaledInput
                          value={value ?? 0}
                          unit="money"
                          label={`${col(k)} — ${name(r, i)}`}
                          disabled={disabled || value === null}
                          className="w-20"
                          onChange={(v) => set(i, { ...r, [k]: v })}
                        />
                        <label className="flex items-center gap-1 whitespace-nowrap text-caption text-text-2">
                          <input
                            type="checkbox"
                            checked={value === null}
                            disabled={disabled}
                            data-testid={`hyp-rate-${i}-${k}-na`}
                            onChange={(e) => set(i, { ...r, [k]: e.target.checked ? null : 0 })}
                          />
                          {t('pedagogy.edit.rates.notAllowed')}
                        </label>
                      </div>
                    </td>
                  );
                })}
                {programs.map((p) => (
                  <td key={p.code} className="px-2 py-1.5">
                    <ScaledInput
                      value={r.weights[p.code] ?? 0}
                      unit="ratio"
                      label={`${t('pedagogy.edit.rates.weight', { program: p.code })} — ${name(r, i)}`}
                      disabled={disabled}
                      className="w-20"
                      onChange={(v) => set(i, { ...r, weights: { ...r.weights, [p.code]: v } })}
                    />
                  </td>
                ))}
                <td className="py-1.5 ps-2 text-end">
                  <Button
                    variant="ghost"
                    size="icon"
                    disabled={disabled}
                    aria-label={`${t('pedagogy.edit.rates.remove')} — ${name(r, i)}`}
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
