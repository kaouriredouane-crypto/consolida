import * as Dialog from '@radix-ui/react-dialog';
import { ArrowLeft, ArrowRight } from 'lucide-react';
import { useState } from 'react';
import type { ProjectStatus } from '@/backend';
import { Button } from '@/components/ui/button';
import { Stepper } from '@/components/ui/stepper';
import { useSettings } from '@/features/settings/use-settings';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, useCan, useProjectStatus, useStatusMutation, useStructure } from '@/project/use-project';
import { ChartStep, UsersStep } from './chart-users-steps';
import { HoldingStep } from './holding-step';
import { BusStep, EntitiesStep } from './structure-steps';

const STEPS = ['holding', 'entities', 'bus', 'chart', 'users'] as const;

/**
 * First-setup assistant (EX-F04): holding, entities, BUs, chart of
 * accounts (proposed template), users. Every step can be skipped, and the
 * whole assistant too; it is shown once, to users who manage the structure.
 */
export function SetupWizard() {
  const { t, tc } = useCodeT();
  const status = useProjectStatus().data;
  const canManage = useCan('MANAGE_STRUCTURE');
  const pending = status?.state === 'OPEN' && status.meta?.setupDone === false && canManage;
  const settings = useSettings();
  const structure = useStructure();
  const [step, setStep] = useState(0);
  const finish = useStatusMutation(() => rpc<ProjectStatus>({ cmd: 'completeSetup' }));
  if (!pending) return null;
  const view = settings.data;
  const tree = structure.data;
  const last = step === STEPS.length - 1;
  const key = STEPS[step] ?? 'holding';

  return (
    <Dialog.Root open onOpenChange={(o) => !o && finish.mutate(undefined)}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-50 bg-overlay" />
        <Dialog.Content
          data-testid="setup-wizard"
          className="fixed inset-0 z-50 flex flex-col bg-surface shadow-float outline-none md:inset-auto md:left-1/2 md:top-1/2 md:max-h-[88dvh] md:w-[min(960px,calc(100%-4rem))] md:-translate-x-1/2 md:-translate-y-1/2 md:rounded-lg md:border md:border-border"
        >
          <header className="flex items-start justify-between gap-4 border-b border-border px-6 py-4">
            <div className="min-w-0">
              <Dialog.Title className="text-h2 font-semibold">{t('setup.title')}</Dialog.Title>
              <Dialog.Description className="mt-0.5 text-small text-text-2">
                {t('setup.subtitle')}
              </Dialog.Description>
            </div>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => finish.mutate(undefined)}
              data-testid="setup-skip-all"
            >
              {t('setup.skipAll')}
            </Button>
          </header>
          <div className="grid min-h-0 flex-1 grid-cols-1 md:grid-cols-[220px_minmax(0,1fr)]">
            <aside className="hidden border-e border-border p-4 md:block">
              <Stepper
                label={t('setup.title')}
                steps={STEPS.map((s) => tc(`setup.steps.${s}`))}
                current={step}
                onSelect={setStep}
                selectable={() => true}
              />
            </aside>
            <section className="min-h-0 overflow-y-auto px-6 py-5" aria-labelledby="setup-step-title">
              <p className="caption-label text-text-3">
                {t('setup.stepOf', { current: step + 1, total: STEPS.length })}
              </p>
              <h3 id="setup-step-title" className="mt-1 text-h3 font-semibold">
                {tc(`setup.steps.${key}`)}
              </h3>
              <p className="mt-1 mb-5 text-small text-text-2">{tc(`setup.intro.${key}`)}</p>
              {!view || !tree ? null : key === 'holding' ? (
                <HoldingStep holding={view.holding} />
              ) : key === 'entities' ? (
                <EntitiesStep structure={tree} currency={view.holding.currency} />
              ) : key === 'bus' ? (
                <BusStep structure={tree} />
              ) : key === 'chart' ? (
                <ChartStep structure={tree} accounts={view.settings.accounts.length} />
              ) : (
                <UsersStep structure={tree} />
              )}
            </section>
          </div>
          <footer className="flex items-center justify-between gap-3 border-t border-border px-6 py-4">
            <Button variant="ghost" disabled={step === 0} onClick={() => setStep(step - 1)}>
              <ArrowLeft className="rtl:-scale-x-100" aria-hidden="true" />
              {t('setup.back')}
            </Button>
            {finish.error ? (
              <p role="alert" className="text-small text-negative">
                {errorMessage(t, finish.error)}
              </p>
            ) : null}
            {last ? (
              <Button
                disabled={finish.isPending}
                onClick={() => finish.mutate(undefined)}
                data-testid="setup-finish"
              >
                {t('setup.finish')}
              </Button>
            ) : (
              <Button onClick={() => setStep(step + 1)} data-testid="setup-next">
                {t('setup.next')}
                <ArrowRight className="rtl:-scale-x-100" aria-hidden="true" />
              </Button>
            )}
          </footer>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
