import { Plus, Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { StatModel } from '@/backend/generated/StatModel';
import { Button } from '@/components/ui/button';
import { Input, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { addCohort, curriculaOf, removeCohort, setCohort } from './model-ops';
import { ScaledInput } from './scaled-input';

interface Props {
  model: StatModel;
  disabled: boolean;
  onChange: (model: StatModel) => void;
}

/** Cohorts of the statistical method (EX-PE11, v1.2): added, named and removed in the application. */
export function StatCohortsEditor({ model, disabled, onChange }: Props) {
  const { t, tc } = useCodeT();
  const [picked, setPicked] = useState('');
  const program = model.programs.some((p) => p.code === picked) ? picked : (model.programs[0]?.code ?? '');
  const head = (k: string) => tc(`pedagogy.export.cols.${k}`);
  const noCurriculum = program !== '' && curriculaOf(model, program).length === 0;
  return (
    <div className="flex flex-col gap-3" data-testid="hyp-headcounts">
      <div className="flex flex-wrap items-end justify-end gap-2">
        {noCurriculum ? (
          <p className="me-auto text-caption text-warning-text" data-testid="hyp-cohorts-nocurriculum">
            {t('pedagogy.edit.cohorts.noCurriculum')}
          </p>
        ) : null}
        <Select
          value={program}
          disabled={disabled || model.programs.length === 0}
          aria-label={t('pedagogy.edit.curricula.program')}
          className="h-8 w-44"
          data-testid="hyp-cohorts-program"
          onChange={(e) => setPicked(e.target.value)}
        >
          {model.programs.map((p) => (
            <option key={p.code} value={p.code}>
              {p.label || p.code}
            </option>
          ))}
        </Select>
        <Button
          variant="secondary"
          size="sm"
          disabled={disabled || !program || noCurriculum}
          onClick={() => onChange(addCohort(model, program))}
          data-testid="hyp-cohorts-add"
        >
          <Plus aria-hidden="true" />
          {t('pedagogy.edit.cohorts.add')}
        </Button>
      </div>
      {model.cohorts.length === 0 ? (
        <p className="rounded-sm bg-surface-2 px-4 py-3 text-small text-text-2">
          {t('pedagogy.edit.cohorts.empty')}
        </p>
      ) : (
        <div className="relative overflow-x-auto">
          <table className="w-full min-w-[640px] text-small">
            <thead className="text-caption uppercase tracking-wide text-text-3">
              <tr>
                <th className="py-2 pe-2 text-start font-medium">{head('cohort')}</th>
                <th className="px-2 py-2 text-start font-medium">{t('pedagogy.edit.curricula.program')}</th>
                <th className="px-2 py-2 text-start font-medium">{t('pedagogy.edit.cohorts.level')}</th>
                <th className="px-2 py-2 text-start font-medium">{head('curriculum')}</th>
                <th className="px-2 py-2 text-end font-medium">{head('headcount')}</th>
                <th className="py-2 ps-2">
                  <span className="sr-only">{t('pedagogy.edit.cohorts.remove')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {model.cohorts.map((c, i) => {
                const name = c.label || `#${i + 1}`;
                const set = (patch: Partial<typeof c>) => onChange(setCohort(model, i, { ...c, ...patch }));
                return (
                  <tr key={i} className="border-t border-border" data-testid={`hyp-cohort-${i}`}>
                    <td className="py-1.5 pe-2">
                      <Input
                        value={c.label}
                        maxLength={200}
                        disabled={disabled}
                        aria-label={`${head('cohort')} — #${i + 1}`}
                        className="h-8 w-40"
                        onChange={(e) => set({ label: e.target.value })}
                      />
                    </td>
                    <td className="px-2 py-1.5 text-text-2">{c.program}</td>
                    <td className="px-2 py-1.5">
                      <ScaledInput
                        value={c.level}
                        unit="int"
                        label={`${t('pedagogy.edit.cohorts.level')} — ${name}`}
                        disabled={disabled}
                        className="w-14"
                        onChange={(v) => set({ level: v })}
                      />
                    </td>
                    <td className="px-2 py-1.5">
                      <Select
                        value={c.curriculum}
                        disabled={disabled}
                        aria-label={`${head('curriculum')} — ${name}`}
                        className="h-8 w-full max-w-48"
                        data-testid={`hyp-cohort-curriculum-${i}`}
                        onChange={(e) => set({ curriculum: e.target.value })}
                      >
                        {curriculaOf(model, c.program).map((x) => (
                          <option key={x} value={x}>
                            {x}
                          </option>
                        ))}
                      </Select>
                    </td>
                    <td className="px-2 py-1.5 text-end">
                      <ScaledInput
                        value={c.headcount}
                        unit="int"
                        label={`${head('headcount')} — ${name}`}
                        disabled={disabled}
                        className="w-20 sm:w-28"
                        testId={`hyp-headcount-${i}`}
                        onChange={(v) => set({ headcount: v })}
                      />
                    </td>
                    <td className="py-1.5 ps-2 text-end">
                      <Button
                        variant="ghost"
                        size="icon"
                        disabled={disabled}
                        aria-label={`${t('pedagogy.edit.cohorts.remove')} — ${name}`}
                        onClick={() => onChange(removeCohort(model, i))}
                      >
                        <Trash2 aria-hidden="true" />
                      </Button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
