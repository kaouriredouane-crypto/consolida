import { PencilLine, Plus, Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { StatModel } from '@/backend/generated/StatModel';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import {
  addProgram,
  permanentsOf,
  programInUse,
  removeProgram,
  renameProgram,
  setPermanents,
} from './model-ops';
import { NameDialog } from './name-dialog';
import { ScaledInput } from './scaled-input';

interface Props {
  model: StatModel;
  disabled: boolean;
  onChange: (model: StatModel) => void;
}

/** Programs of the pole (v1.2): name, APP teachers and permanent staff costs. */
export function ProgramsEditor({ model, disabled, onChange }: Props) {
  const { t, tc } = useCodeT();
  const col = (k: string) => tc(`pedagogy.edit.programs.cols.${k}`);
  const [adding, setAdding] = useState(false);
  const [renaming, setRenaming] = useState<string | null>(null);
  const codes = model.programs.map((p) => p.code);
  return (
    <div className="flex flex-col gap-3" data-testid="hyp-programs">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="max-w-3xl text-caption text-text-3">{t('pedagogy.edit.programs.help')}</p>
        <Button
          variant="secondary"
          size="sm"
          disabled={disabled}
          onClick={() => setAdding(true)}
          data-testid="hyp-programs-add"
        >
          <Plus aria-hidden="true" />
          {t('pedagogy.edit.programs.add')}
        </Button>
      </div>
      {model.programs.length === 0 ? (
        <p
          className="rounded-sm bg-surface-2 px-4 py-3 text-small text-text-2"
          data-testid="hyp-programs-empty"
        >
          {t('pedagogy.edit.programs.empty')}
        </p>
      ) : (
        <div className="relative overflow-x-auto">
          <table className="w-full min-w-[860px] text-small">
            <thead className="text-caption uppercase tracking-wide text-text-3">
              <tr>
                {['code', 'label', 'app', 'hourly', 'payroll', 'share'].map((k) => (
                  <th key={k} className="px-2 py-2 text-start font-medium first:ps-0">
                    {col(k)}
                  </th>
                ))}
                <th className="py-2 ps-2">
                  <span className="sr-only">{t('pedagogy.edit.programs.remove')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {model.programs.map((p, i) => {
                const perm = permanentsOf(model, p.code);
                const used = programInUse(model, p.code);
                const setProgram = (patch: Partial<typeof p>) =>
                  onChange({
                    ...model,
                    programs: model.programs.map((x, k) => (k === i ? { ...x, ...patch } : x)),
                  });
                return (
                  <tr key={p.code} className="border-t border-border" data-testid={`hyp-program-${i}`}>
                    <td className="py-1.5 pe-2">
                      <div className="flex items-center gap-1">
                        <span className="font-medium text-text">{p.code}</span>
                        <Button
                          variant="ghost"
                          size="icon"
                          disabled={disabled}
                          aria-label={`${t('pedagogy.edit.programs.rename')} — ${p.code}`}
                          onClick={() => setRenaming(p.code)}
                        >
                          <PencilLine aria-hidden="true" />
                        </Button>
                      </div>
                    </td>
                    <td className="px-2 py-1.5">
                      <Input
                        value={p.label}
                        maxLength={200}
                        disabled={disabled}
                        aria-label={`${col('label')} — ${p.code}`}
                        className="h-8 w-48"
                        onChange={(e) => setProgram({ label: e.target.value })}
                      />
                    </td>
                    <td className="px-2 py-1.5">
                      <ScaledInput
                        value={p.appTeachers}
                        unit="int"
                        label={`${col('app')} — ${p.code}`}
                        disabled={disabled}
                        className="w-16"
                        onChange={(v) => setProgram({ appTeachers: v })}
                      />
                    </td>
                    <td className="px-2 py-1.5">
                      <ScaledInput
                        value={perm.hourlyCents}
                        unit="money"
                        label={`${col('hourly')} — ${p.code}`}
                        disabled={disabled}
                        className="w-24"
                        onChange={(v) => onChange(setPermanents(model, { ...perm, hourlyCents: v }))}
                      />
                    </td>
                    <td className="px-2 py-1.5">
                      <ScaledInput
                        value={perm.payrollCents}
                        unit="money"
                        label={`${col('payroll')} — ${p.code}`}
                        disabled={disabled}
                        className="w-32"
                        onChange={(v) => onChange(setPermanents(model, { ...perm, payrollCents: v }))}
                      />
                    </td>
                    <td className="px-2 py-1.5">
                      <ScaledInput
                        value={perm.sharePpm}
                        unit="ratio"
                        label={`${col('share')} — ${p.code}`}
                        disabled={disabled}
                        className="w-20"
                        onChange={(v) => onChange(setPermanents(model, { ...perm, sharePpm: v }))}
                      />
                    </td>
                    <td className="py-1.5 ps-2 text-end">
                      <Button
                        variant="ghost"
                        size="icon"
                        disabled={disabled || used}
                        title={used ? t('pedagogy.edit.programs.inUse') : undefined}
                        aria-label={`${t('pedagogy.edit.programs.remove')} — ${p.code}`}
                        onClick={() => onChange(removeProgram(model, p.code))}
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
      <NameDialog
        open={adding}
        title={t('pedagogy.edit.programs.addTitle')}
        body={t('pedagogy.edit.programs.addBody')}
        initial=""
        taken={codes}
        testId="hyp-programs-add-dialog"
        onCancel={() => setAdding(false)}
        onSubmit={(name) => {
          onChange(addProgram(model, name));
          setAdding(false);
        }}
      />
      <NameDialog
        key={`rename-${renaming ?? ''}`}
        open={renaming !== null}
        title={t('pedagogy.edit.programs.renameTitle')}
        body={t('pedagogy.edit.programs.renameBody')}
        initial={renaming ?? ''}
        taken={codes.filter((c) => c !== renaming)}
        testId="hyp-programs-rename-dialog"
        onCancel={() => setRenaming(null)}
        onSubmit={(name) => {
          if (renaming) onChange(renameProgram(model, renaming, name));
          setRenaming(null);
        }}
      />
    </div>
  );
}
