import { CheckCircle2, CopyPlus, PencilLine, Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { RateMode } from '@/backend/generated/RateMode';
import type { StatModel } from '@/backend/generated/StatModel';
import type { StatScenario } from '@/backend/generated/StatScenario';
import { Button } from '@/components/ui/button';
import { Select } from '@/components/ui/field';
import { StatusChip } from '@/components/ui/status-chip';
import { useCodeT } from '@/lib/i18n-helpers';
import { activate, addVariant, removeVariant, scenariosOf, setScenario } from './model-ops';
import { NameDialog } from './name-dialog';
import { ScaledInput } from './scaled-input';

type RatioKey =
  'headcountVarPpm' | 'vacSharePpm' | 'rateVarPpm' | 'internshipVarPpm' | 'sizeVarPpm' | 'rasRatePpm';

/** Label key under `pedagogy.export.params.` → field of the scenario. */
const RATIOS: [string, RatioKey][] = [
  ['headcountVar', 'headcountVarPpm'],
  ['vacShare', 'vacSharePpm'],
  ['rateVar', 'rateVarPpm'],
  ['internshipVar', 'internshipVarPpm'],
  ['sizeVar', 'sizeVarPpm'],
  ['rasRate', 'rasRatePpm'],
];
const MAX_VARIANTS = 12;

interface Props {
  model: StatModel;
  disabled: boolean;
  onChange: (model: StatModel) => void;
}

type Dialog = { kind: 'copy' | 'rename'; index: number } | null;

/** Active scenario and variants, edited side by side (`02_Hypothèses!B66:M66`). */
export function ScenariosEditor({ model, disabled, onChange }: Props) {
  const { t, tc } = useCodeT();
  const [dialog, setDialog] = useState<Dialog>(null);
  const all = scenariosOf(model);
  const names = all.map((s) => s.code);
  const set = (i: number, s: StatScenario) => onChange(setScenario(model, i, s));
  const cell = (
    i: number,
    s: StatScenario,
    id: string,
    key: string,
    value: number,
    apply: (v: number) => StatScenario,
  ) => (
    <td key={i} className="px-2 py-1.5">
      <ScaledInput
        value={value}
        unit="ratio"
        negative
        label={`${key} — ${s.code}`}
        disabled={disabled}
        className="w-24"
        testId={`hyp-scenario-${i}-${id}`}
        onChange={(v) => set(i, apply(v))}
      />
    </td>
  );
  return (
    <div className="flex flex-col gap-3" data-testid="hyp-scenarios">
      <p className="text-caption text-text-3">{t('pedagogy.edit.scenarios.help')}</p>
      <div tabIndex={0} className="scroll-region overflow-x-auto">
        <table className="w-full text-small" style={{ minWidth: 220 + all.length * 150 }}>
          <thead>
            <tr className="align-top">
              <th className="py-2 pe-2 text-start text-caption font-medium uppercase tracking-wide text-text-3">
                {t('pedagogy.edit.scenarios.field')}
              </th>
              {all.map((s, i) => (
                <th key={i} scope="col" className="px-2 py-2 text-start font-medium">
                  <div className="flex flex-col gap-1.5">
                    <span
                      className="text-small font-semibold text-text"
                      data-testid={`hyp-scenario-name-${i}`}
                    >
                      {s.code}
                    </span>
                    {i === 0 ? (
                      <StatusChip tone="accent" className="self-start">
                        {t('pedagogy.edit.scenarios.active')}
                      </StatusChip>
                    ) : null}
                    <div className="flex flex-wrap gap-1">
                      {i > 0 ? (
                        <Button
                          variant="ghost"
                          size="icon"
                          disabled={disabled}
                          aria-label={`${t('pedagogy.edit.scenarios.activate')} — ${s.code}`}
                          title={t('pedagogy.edit.scenarios.activate')}
                          data-testid={`hyp-scenario-activate-${i}`}
                          onClick={() => onChange(activate(model, i))}
                        >
                          <CheckCircle2 aria-hidden="true" />
                        </Button>
                      ) : null}
                      <Button
                        variant="ghost"
                        size="icon"
                        disabled={disabled || model.variants.length >= MAX_VARIANTS}
                        aria-label={`${t('pedagogy.edit.scenarios.copy')} — ${s.code}`}
                        title={t('pedagogy.edit.scenarios.copy')}
                        data-testid={`hyp-scenario-copy-${i}`}
                        onClick={() => setDialog({ kind: 'copy', index: i })}
                      >
                        <CopyPlus aria-hidden="true" />
                      </Button>
                      <Button
                        variant="ghost"
                        size="icon"
                        disabled={disabled}
                        aria-label={`${t('pedagogy.edit.scenarios.rename')} — ${s.code}`}
                        title={t('pedagogy.edit.scenarios.rename')}
                        onClick={() => setDialog({ kind: 'rename', index: i })}
                      >
                        <PencilLine aria-hidden="true" />
                      </Button>
                      {i > 0 ? (
                        <Button
                          variant="ghost"
                          size="icon"
                          disabled={disabled}
                          aria-label={`${t('pedagogy.edit.scenarios.remove')} — ${s.code}`}
                          title={t('pedagogy.edit.scenarios.remove')}
                          onClick={() => onChange(removeVariant(model, i))}
                        >
                          <Trash2 aria-hidden="true" />
                        </Button>
                      ) : null}
                    </div>
                  </div>
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {RATIOS.map(([label, key]) => (
              <tr key={key} className="border-t border-border">
                <th scope="row" className="py-1.5 pe-2 text-start font-normal">
                  {tc(`pedagogy.export.params.${label}`)} (%)
                </th>
                {all.map((s, i) =>
                  cell(i, s, label, tc(`pedagogy.export.params.${label}`), s[key], (v) => ({
                    ...s,
                    [key]: v,
                  })),
                )}
              </tr>
            ))}
            {model.programs.map((p) => {
              const label = t('pedagogy.edit.scenarios.cursor', { program: p.code });
              return (
                <tr key={p.code} className="border-t border-border">
                  <th scope="row" className="py-1.5 pe-2 text-start font-normal">
                    {label} (%)
                  </th>
                  {all.map((s, i) =>
                    cell(i, s, `cursor-${p.code}`, label, s.cursorsPpm[p.code] ?? 0, (v) => ({
                      ...s,
                      cursorsPpm: { ...s.cursorsPpm, [p.code]: v },
                    })),
                  )}
                </tr>
              );
            })}
            <tr className="border-t border-border">
              <th scope="row" className="py-1.5 pe-2 text-start font-normal">
                {t('pedagogy.edit.scenarios.rateMode')}
              </th>
              {all.map((s, i) => (
                <td key={i} className="px-2 py-1.5">
                  <Select
                    value={s.rateMode}
                    disabled={disabled}
                    aria-label={`${t('pedagogy.edit.scenarios.rateMode')} — ${s.code}`}
                    className="h-8 w-28"
                    onChange={(e) => set(i, { ...s, rateMode: e.target.value as RateMode })}
                  >
                    {(['AVERAGE', 'MAXIMUM'] as const).map((m) => (
                      <option key={m} value={m}>
                        {tc(`pedagogy.edit.scenarios.modes.${m}`)}
                      </option>
                    ))}
                  </Select>
                </td>
              ))}
            </tr>
          </tbody>
        </table>
      </div>
      <NameDialog
        key={dialog ? `${dialog.kind}-${dialog.index}` : 'none'}
        open={dialog !== null}
        title={t(
          dialog?.kind === 'rename'
            ? 'pedagogy.edit.scenarios.renameTitle'
            : 'pedagogy.edit.scenarios.copyTitle',
        )}
        body={t('pedagogy.edit.scenarios.nameBody')}
        initial={dialog?.kind === 'rename' ? (names[dialog.index] ?? '') : ''}
        taken={names.filter((_, i) => dialog?.kind !== 'rename' || i !== dialog.index)}
        testId="hyp-scenario-dialog"
        onCancel={() => setDialog(null)}
        onSubmit={(name) => {
          if (dialog?.kind === 'copy') onChange(addVariant(model, dialog.index, name));
          else if (dialog) {
            const s = all[dialog.index];
            if (s) set(dialog.index, { ...s, code: name });
          }
          setDialog(null);
        }}
      />
    </div>
  );
}
