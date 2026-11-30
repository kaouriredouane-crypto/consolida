import { Check } from 'lucide-react';
import { cn } from '@/lib/cn';

interface StepperProps {
  steps: string[];
  current: number;
  label: string;
  onSelect?: (index: number) => void;
  selectable?: (index: number) => boolean;
}

/** Vertical list of wizard steps (DESIGN §5: steps on the left). */
export function Stepper({ steps, current, label, onSelect, selectable }: StepperProps) {
  return (
    <nav aria-label={label}>
      <ol className="flex flex-col gap-1">
        {steps.map((step, i) => {
          const done = i < current;
          const active = i === current;
          const canSelect = Boolean(onSelect && selectable?.(i));
          return (
            <li key={step}>
              <button
                type="button"
                disabled={!canSelect}
                aria-current={active ? 'step' : undefined}
                onClick={() => onSelect?.(i)}
                className={cn(
                  'flex w-full items-center gap-3 rounded-sm px-3 py-2 text-start text-small transition-colors',
                  active ? 'bg-accent-soft font-medium text-accent' : done ? 'text-text' : 'text-text-3',
                  canSelect && !active ? 'hover:bg-surface-2' : '',
                )}
              >
                <span
                  aria-hidden="true"
                  className={cn(
                    'grid size-6 shrink-0 place-items-center rounded-full text-caption font-semibold',
                    active
                      ? 'bg-accent text-accent-contrast'
                      : done
                        ? 'bg-positive/15 text-positive-text'
                        : 'border border-border',
                  )}
                >
                  {done ? <Check className="size-3.5" /> : i + 1}
                </span>
                {step}
              </button>
            </li>
          );
        })}
      </ol>
    </nav>
  );
}
