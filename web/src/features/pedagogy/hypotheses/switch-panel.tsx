import { ArrowRightLeft } from 'lucide-react';
import { useState } from 'react';
import type { StatModel } from '@/backend/generated/StatModel';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Input } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useSwitch } from './use-hypotheses';

interface Props {
  model: StatModel;
  hasNominal: boolean;
  canEdit: boolean;
  onDone: () => void;
}

/** Switch of a program to the nominative method (EX-PE02). */
export function SwitchPanel({ model, hasNominal, canEdit, onDone }: Props) {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const run = useSwitch();
  const [start, setStart] = useState('2026-10');
  const [program, setProgram] = useState<string | null>(null);
  const go = (code: string) =>
    run.mutate(
      { program: code, start },
      {
        onSuccess: (r) => {
          setProgram(null);
          push({ text: t('pedagogy.edit.switched', { count: r.lines }) });
          onDone();
        },
      },
    );
  return (
    <div className="flex flex-col gap-4" data-testid="hyp-switch">
      <p className="text-small text-text-2">{t('pedagogy.edit.switchIntro')}</p>
      <label className="flex flex-wrap items-center gap-3 text-small text-text">
        {t('pedagogy.edit.switchStart')}
        <Input
          type="month"
          value={start}
          onChange={(e) => setStart(e.target.value)}
          className="w-44"
          disabled={!canEdit}
          data-testid="hyp-switch-start"
        />
      </label>
      <ul className="flex flex-col divide-y divide-border">
        {model.programs.map((p) => {
          const cohorts = model.cohorts.filter((c) => c.program === p.code);
          const students = cohorts.reduce((s, c) => s + c.headcount, 0);
          return (
            <li key={p.code} className="flex flex-wrap items-center justify-between gap-3 py-3">
              <div>
                <p className="text-small font-medium text-text">{p.label}</p>
                <p className="text-caption text-text-3">
                  {t('pedagogy.edit.programDetail', { cohorts: cohorts.length, students })}
                </p>
              </div>
              {canEdit ? (
                <Button
                  variant="secondary"
                  size="sm"
                  disabled={run.isPending}
                  onClick={() => (hasNominal ? setProgram(p.code) : go(p.code))}
                  data-testid={`hyp-switch-${p.code}`}
                >
                  <ArrowRightLeft aria-hidden="true" />
                  {t('pedagogy.edit.switch')}
                </Button>
              ) : null}
            </li>
          );
        })}
      </ul>
      {run.error && program === null ? (
        <p role="alert" className="text-small text-negative">
          {errorMessage(t, run.error)}
        </p>
      ) : null}
      <ConfirmDialog
        open={program !== null}
        title={t('pedagogy.edit.switchTitle')}
        body={t('pedagogy.edit.switchBody')}
        confirmLabel={t('pedagogy.edit.switch')}
        cancelLabel={t('settings.cancel')}
        pending={run.isPending}
        error={run.error ? errorMessage(t, run.error) : null}
        onCancel={() => setProgram(null)}
        onConfirm={() => program && go(program)}
      />
    </div>
  );
}
