import { ChevronRight } from 'lucide-react';
import type { BridgeStep } from '@/backend/generated/BridgeStep';
import { VarianceText } from '@/components/ui/variance';
import { formatAmount, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  steps: BridgeStep[];
  labelOf: (code: string) => string;
  unit: Unit;
  drillable: boolean;
  onOpen: (step: BridgeStep) => void;
}

/** The steps of the cascade as a table: keyboard access to the drill. */
export function StepTable({ steps, labelOf, unit, drillable, onOpen }: Props) {
  const { t } = useCodeT();
  return (
    <section className="rounded-md border border-border bg-surface shadow-card" aria-labelledby="steps-title">
      <h2 id="steps-title" className="px-5 pt-4 text-h3 font-semibold text-text sm:px-6">
        {t('bridge.stepsTitle')}
      </h2>
      <ul className="mt-2 divide-y divide-border/60 px-2 pb-2 sm:px-3" data-testid="bridge-steps">
        {steps.map((s, i) => {
          const delta = s.kind === 'DELTA';
          const canOpen = drillable && delta && s.code !== 'OTHERS';
          const amount = (
            <span className="shrink-0 text-body font-medium tabular">
              {delta ? (
                <VarianceText favorable={s.amount >= 0}>
                  {s.amount > 0 ? '+' : ''}
                  {formatAmount(s.amount, unit)}
                </VarianceText>
              ) : (
                formatAmount(s.amount, unit)
              )}
            </span>
          );
          const label = (
            <span
              className={
                delta ? 'min-w-0 truncate text-body text-text' : 'min-w-0 truncate font-semibold text-text'
              }
            >
              {labelOf(s.code)}
            </span>
          );
          return (
            <li key={`${s.code}-${i}`}>
              {canOpen ? (
                <button
                  type="button"
                  onClick={() => onOpen(s)}
                  className="flex w-full items-center justify-between gap-3 rounded-sm px-3 py-2.5 text-start hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-accent"
                  data-testid="bridge-step"
                  data-code={s.code}
                >
                  {label}
                  <span className="flex items-center gap-2">
                    {amount}
                    <ChevronRight className="rtl:-scale-x-100 size-4 text-text-3" aria-hidden="true" />
                  </span>
                </button>
              ) : (
                <div className="flex items-center justify-between gap-3 px-3 py-2.5 pe-9" data-code={s.code}>
                  {label}
                  {amount}
                </div>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
