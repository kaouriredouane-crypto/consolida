import { Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { BudgetSemester } from '@/backend/generated/BudgetSemester';
import type { CurriculumLine } from '@/backend/generated/CurriculumLine';
import type { InternshipNature } from '@/backend/generated/InternshipNature';
import { Button } from '@/components/ui/button';
import { Input, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { ScaledInput } from './scaled-input';

const PAGE = 20;
const SEMESTERS: BudgetSemester[] = ['S1', 'S2', 'BOTH'];
const INTERNSHIPS: InternshipNature[] = ['NONE', 'PROGRAMME', 'INITIATION', 'HOURS'];
const HOURS = ['cm', 'app', 'td', 'tp', 'stage', 'eval', 'weeks'] as const;

interface Props {
  /** Lines of the curriculum with their index in the model. */
  rows: { line: CurriculumLine; index: number }[];
  disabled: boolean;
  onChange: (index: number, line: CurriculumLine) => void;
  onRemove: (index: number) => void;
}

/** Lines of one curriculum: year, semester, module, hours by nature (EX-PE10). */
export function CurriculumLines({ rows, disabled, onChange, onRemove }: Props) {
  const { t, tc } = useCodeT();
  const [page, setPage] = useState(0);
  const pages = Math.max(1, Math.ceil(rows.length / PAGE));
  const current = Math.min(page, pages - 1);
  const shown = rows.slice(current * PAGE, current * PAGE + PAGE);
  const col = (k: string) => tc(`pedagogy.edit.curricula.cols.${k}`);
  const name = (l: CurriculumLine) => l.code || l.label || t('pedagogy.edit.curricula.newLine');
  return (
    <div className="flex flex-col gap-3">
      <div className="relative overflow-x-auto">
        <table className="w-full min-w-[1080px] text-small" data-testid="hyp-curriculum-lines">
          <thead className="text-caption uppercase tracking-wide text-text-3">
            <tr>
              {['year', 'semester', 'code', 'label', ...HOURS, 'internship', ''].map((k) => (
                <th key={k} className="px-1.5 py-2 text-left font-medium first:pl-0">
                  {k ? col(k) : <span className="sr-only">{t('pedagogy.edit.curricula.remove')}</span>}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {shown.map(({ line: l, index }) => (
              <tr key={index} className="border-t border-border" data-testid={`hyp-line-${index}`}>
                <td className="py-1.5 pr-1.5">
                  <ScaledInput
                    value={l.year}
                    unit="int"
                    label={`${col('year')} — ${name(l)}`}
                    disabled={disabled}
                    className="w-12"
                    onChange={(v) => onChange(index, { ...l, year: v })}
                  />
                </td>
                <td className="px-1.5 py-1.5">
                  <Select
                    value={l.semester}
                    disabled={disabled}
                    aria-label={`${col('semester')} — ${name(l)}`}
                    className="h-8 w-28"
                    onChange={(e) => onChange(index, { ...l, semester: e.target.value as BudgetSemester })}
                  >
                    {SEMESTERS.map((s) => (
                      <option key={s} value={s}>
                        {tc(`pedagogy.edit.curricula.semesters.${s}`)}
                      </option>
                    ))}
                  </Select>
                </td>
                <td className="px-1.5 py-1.5">
                  <Input
                    value={l.code}
                    maxLength={200}
                    disabled={disabled}
                    aria-label={`${col('code')} — ${name(l)}`}
                    className="h-8 w-24"
                    onChange={(e) => onChange(index, { ...l, code: e.target.value })}
                  />
                </td>
                <td className="px-1.5 py-1.5">
                  <Input
                    value={l.label}
                    maxLength={200}
                    disabled={disabled}
                    aria-label={`${col('label')} — ${name(l)}`}
                    className="h-8 w-44"
                    onChange={(e) => onChange(index, { ...l, label: e.target.value })}
                  />
                </td>
                {HOURS.map((k) => (
                  <td key={k} className="px-1.5 py-1.5">
                    <ScaledInput
                      value={l[k]}
                      unit="hours"
                      label={`${col(k)} — ${name(l)}`}
                      disabled={disabled}
                      className="w-14"
                      testId={`hyp-line-${index}-${k}`}
                      onChange={(v) => onChange(index, { ...l, [k]: v })}
                    />
                  </td>
                ))}
                <td className="px-1.5 py-1.5">
                  <Select
                    value={l.nature}
                    disabled={disabled}
                    aria-label={`${col('internship')} — ${name(l)}`}
                    className="h-8 w-32"
                    onChange={(e) => {
                      const nature = e.target.value as InternshipNature;
                      onChange(index, { ...l, nature, internship: nature !== 'NONE' });
                    }}
                  >
                    {INTERNSHIPS.map((n) => (
                      <option key={n} value={n}>
                        {tc(`pedagogy.edit.curricula.internships.${n}`)}
                      </option>
                    ))}
                  </Select>
                </td>
                <td className="py-1.5 pl-1.5 text-right">
                  <Button
                    variant="ghost"
                    size="icon"
                    disabled={disabled}
                    aria-label={`${t('pedagogy.edit.curricula.remove')} — ${name(l)}`}
                    onClick={() => onRemove(index)}
                  >
                    <Trash2 aria-hidden="true" />
                  </Button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {rows.length === 0 ? (
        <p className="py-4 text-small text-text-3">{t('pedagogy.edit.curricula.empty')}</p>
      ) : null}
      {pages > 1 ? (
        <div className="flex items-center justify-end gap-2 text-small text-text-2">
          <Button variant="ghost" size="sm" disabled={current === 0} onClick={() => setPage(current - 1)}>
            {t('pedagogy.edit.previous')}
          </Button>
          <span className="tabular">
            {current + 1} / {pages}
          </span>
          <Button
            variant="ghost"
            size="sm"
            disabled={current >= pages - 1}
            onClick={() => setPage(current + 1)}
          >
            {t('pedagogy.edit.next')}
          </Button>
        </div>
      ) : null}
    </div>
  );
}
