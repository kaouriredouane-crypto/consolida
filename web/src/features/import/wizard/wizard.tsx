import { ArrowLeft, ArrowRight, RotateCcw } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { Stepper } from '@/components/ui/stepper';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useCan, useStructure } from '@/project/use-project';
import { useSettings } from '../../settings/use-settings';
import { ChecksStep } from './checks-step';
import { ColumnsStep } from './columns-step';
import { CommitStep } from './commit-step';
import { ContextStep } from './context-step';
import { FileStep } from './file-step';
import { MappingStep } from './mapping-step';
import { OrientationStep } from './orientation-step';
import { PreviewStep } from './preview-step';
import { ProfileBanner } from './profile-banner';
import { RangeStep } from './range-step';
import { useWizard } from './store';
import { discardImport, useCheck, useStageSheet } from './use-import';

const STEPS = 9;
const CONTEXT = 4;
const COMMIT = 8;

/** The nine steps of PRD §4.3, on a real file (DESIGN §7, screen 2). */
export function ImportWizard({ onHistory }: { onHistory: () => void }) {
  const { t, tc } = useCodeT();
  const settings = useSettings().data;
  const structure = useStructure().data;
  const canEdit = useCan('EDIT_DATA');
  const versions = settings?.settings.versions ?? [];
  const { step, reached, go, stage, config, check, done } = useWizard();
  const staging = useStageSheet(structure, versions);
  const checking = useCheck();
  const [stageError, setStageError] = useState<string | null>(null);

  const stageSheet = (sheet: string) => {
    setStageError(null);
    staging.mutate(sheet, { onError: (e) => setStageError(errorMessage(t, e)) });
  };
  const configOk = config !== null && config.headerRow < config.firstRow && config.firstRow <= config.lastRow;
  const canNext =
    step === 0 ? stage !== null : step < CONTEXT ? configOk : step === CONTEXT ? configOk : check !== null;
  const next = () => {
    if (step === CONTEXT && config) {
      checking.mutate(config, { onSuccess: () => go(step + 1) });
    } else {
      go(step + 1);
    }
  };

  return (
    <div className="overflow-hidden rounded-lg border border-border bg-surface shadow-card">
      <div className="grid lg:grid-cols-[232px_minmax(0,1fr)]">
        <div className="border-b border-border p-4 lg:border-e lg:border-b-0">
          <Stepper
            label={t('import.title')}
            steps={Array.from({ length: STEPS }, (_, i) => tc(`import.steps.${i + 1}`))}
            current={step}
            onSelect={go}
            selectable={(i) => !done && i <= reached && (i <= CONTEXT || check !== null)}
          />
        </div>
        <section className="min-w-0 p-6" aria-live="polite" data-testid={`import-step-${step + 1}`}>
          <p className="caption-label mb-2 text-text-3">
            {t('import.stepOf', { current: String(step + 1), total: String(STEPS) })}
          </p>
          {!canEdit ? (
            <p
              className="mb-4 rounded-sm bg-surface-2 px-4 py-2.5 text-small text-text-2"
              data-testid="import-readonly"
            >
              {t('import.readOnly')}
            </p>
          ) : null}
          {step <= CONTEXT ? <ProfileBanner structure={structure} versions={versions} /> : null}
          {step === 0 ? (
            <FileStep
              staging={staging.isPending}
              onRead={(sheets) => {
                // The first sheet holding data is analysed straight away.
                const first = useWizard
                  .getState()
                  .file?.workbook.sheets.find((s) => s.rows.some((r) => r.some(Boolean)));
                if (canEdit && (first?.name ?? sheets[0])) stageSheet(first?.name ?? sheets[0] ?? '');
              }}
            />
          ) : null}
          {step === 1 ? <RangeStep onSheet={stageSheet} staging={staging.isPending} /> : null}
          {step === 2 ? <OrientationStep /> : null}
          {step === 3 ? <ColumnsStep /> : null}
          {step === CONTEXT && structure ? (
            <ContextStep
              structure={structure}
              versions={versions}
              error={checking.isError ? errorMessage(t, checking.error) : null}
            />
          ) : null}
          {step === 5 ? (
            <MappingStep
              accounts={settings?.settings.accounts ?? []}
              canMap={settings?.canEdit ?? false}
              policy={settings?.holding.unmappedPolicy ?? 'BLOCK'}
            />
          ) : null}
          {step === 6 ? <ChecksStep currency={settings?.holding.currency ?? 'MAD'} /> : null}
          {step === 7 ? <PreviewStep /> : null}
          {step === COMMIT ? (
            <CommitStep
              currency={settings?.holding.currency ?? 'MAD'}
              canCommit={canEdit}
              onHistory={onHistory}
            />
          ) : null}
          {stageError ? (
            <p
              role="alert"
              className="mt-4 rounded-sm bg-negative/10 px-4 py-2.5 text-small text-negative-text"
              data-testid="import-stage-error"
            >
              {stageError}
            </p>
          ) : null}
        </section>
      </div>
      {done ? null : (
        <footer className="sticky bottom-0 flex items-center justify-between gap-3 border-t border-border bg-surface px-6 py-3">
          <div className="flex gap-2">
            <Button variant="secondary" disabled={step === 0} onClick={() => go(step - 1)}>
              <ArrowLeft className="rtl:-scale-x-100" aria-hidden="true" />
              {t('import.previous')}
            </Button>
            {stage ? (
              <Button variant="ghost" onClick={() => void discardImport()} data-testid="import-restart">
                <RotateCcw aria-hidden="true" />
                <span className="max-sm:sr-only">{t('import.restart')}</span>
              </Button>
            ) : null}
          </div>
          {step < COMMIT ? (
            <Button
              disabled={!canNext || checking.isPending || staging.isPending}
              onClick={next}
              data-testid="import-next"
            >
              {checking.isPending ? t('import.checking') : t('import.next')}
              <ArrowRight className="rtl:-scale-x-100" aria-hidden="true" />
            </Button>
          ) : null}
        </footer>
      )}
    </div>
  );
}
