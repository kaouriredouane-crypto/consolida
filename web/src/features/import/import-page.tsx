import { ArrowLeft, ArrowRight } from 'lucide-react';
import { useState } from 'react';
import { DemoGate } from '@/components/demo-gate';
import { Button } from '@/components/ui/button';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { Stepper } from '@/components/ui/stepper';
import { useCodeT } from '@/lib/i18n-helpers';
import { FilePreview } from './file-preview';
import { ColumnsStep, ContextStep, MappingStep, OrientationStep } from './steps';

const STEPS = ['1', '2', '3', '4', '5', '6', '7', '8', '9'] as const;
const FIRST = 2; // step 3 (orientation)
const LAST = 5; // step 6 (account mapping)

/** Import wizard, steps 3 to 6 of PRD §4.3 (DESIGN §7, screen 2). */
export function ImportPage() {
  const { t, tc } = useCodeT();
  const [step, setStep] = useState(FIRST);
  const [mapped, setMapped] = useState<Set<string>>(new Set());
  const onMap = (code: string, target: string | null) =>
    setMapped((prev) => {
      const next = new Set(prev);
      if (target) next.add(code);
      else next.delete(code);
      return next;
    });

  return (
    <DemoGate skeleton={<Skeleton className="mx-auto h-[640px] max-w-[1280px] rounded-md" />}>
      {(data, lookup) => (
        <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
          <PageHeader
            breadcrumb={[t('nav.groups.data'), t('nav.import')]}
            title={t('import.title')}
            subtitle={t('import.subtitle')}
          />
          <div className="overflow-hidden rounded-lg border border-border bg-surface shadow-card">
            <div className="grid lg:grid-cols-[232px_minmax(0,1fr)_320px]">
              <div className="border-b border-border p-4 lg:border-e lg:border-b-0">
                <Stepper
                  label={t('import.title')}
                  steps={STEPS.map((s) => tc(`import.steps.${s}`))}
                  current={step}
                  onSelect={setStep}
                  selectable={(i) => i >= FIRST && i <= LAST}
                />
              </div>
              <section className="min-w-0 p-6" aria-live="polite" data-testid={`import-step-${step + 1}`}>
                <p className="caption-label mb-2 text-text-3">
                  {t('import.stepOf', { current: String(step + 1), total: String(STEPS.length) })}
                </p>
                {step === 2 ? <OrientationStep sample={data.import} /> : null}
                {step === 3 ? <ColumnsStep sample={data.import} /> : null}
                {step === 4 ? (
                  <ContextStep sample={data.import} entityName={lookup.entityName(data.import.entityCode)} />
                ) : null}
                {step === 5 ? <MappingStep sample={data.import} mapped={mapped} onMap={onMap} /> : null}
              </section>
              <div className="border-t border-border bg-bg/50 p-5 lg:border-s lg:border-t-0">
                <FilePreview sample={data.import} />
              </div>
            </div>
            <footer className="sticky bottom-0 flex items-center justify-between gap-3 border-t border-border bg-surface px-6 py-3">
              <Button variant="secondary" disabled={step <= FIRST} onClick={() => setStep((s) => s - 1)}>
                <ArrowLeft aria-hidden="true" />
                {t('import.previous')}
              </Button>
              <Button disabled={step >= LAST} onClick={() => setStep((s) => s + 1)} data-testid="import-next">
                {t('import.next')}
                <ArrowRight aria-hidden="true" />
              </Button>
            </footer>
          </div>
        </div>
      )}
    </DemoGate>
  );
}
