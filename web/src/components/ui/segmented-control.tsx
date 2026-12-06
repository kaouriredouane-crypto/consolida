import { useRef, type ReactNode } from 'react';
import { cn } from '@/lib/cn';

interface Option<T extends string> {
  value: T;
  label: string;
  icon?: ReactNode;
  /** Shown but not selectable (with an explanation nearby). */
  disabled?: boolean;
}

interface SegmentedControlProps<T extends string> {
  label: string;
  value: T;
  options: readonly Option<T>[];
  onChange: (value: T) => void;
  iconOnly?: boolean;
  testId?: string;
}

/** Accessible single-choice control (radio group semantics, arrow keys). */
export function SegmentedControl<T extends string>({
  label,
  value,
  options,
  onChange,
  iconOnly = false,
  testId,
}: SegmentedControlProps<T>) {
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);

  const move = (delta: number) => {
    let index = options.findIndex((o) => o.value === value);
    for (let step = 0; step < options.length; step++) {
      index = (index + delta + options.length) % options.length;
      const next = options[index];
      if (next && !next.disabled) {
        onChange(next.value);
        buttons.current[index]?.focus();
        return;
      }
    }
  };

  return (
    <div
      role="radiogroup"
      aria-label={label}
      data-testid={testId}
      className="inline-flex h-8 max-w-full shrink-0 items-center gap-0.5 overflow-x-auto rounded-md border border-border bg-surface-2 p-0.5"
      onKeyDown={(event) => {
        if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
          event.preventDefault();
          move(1);
        } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
          event.preventDefault();
          move(-1);
        }
      }}
    >
      {options.map((option, index) => {
        const selected = option.value === value;
        return (
          <button
            key={option.value}
            ref={(element) => {
              buttons.current[index] = element;
            }}
            type="button"
            role="radio"
            aria-checked={selected}
            aria-label={iconOnly ? option.label : undefined}
            title={iconOnly ? option.label : undefined}
            tabIndex={selected ? 0 : -1}
            disabled={option.disabled}
            onClick={() => onChange(option.value)}
            className={cn(
              'inline-flex h-7 items-center justify-center gap-1.5 whitespace-nowrap rounded-sm px-2.5 text-small font-medium',
              'transition-colors duration-150 ease-standard [&_svg]:size-4',
              selected ? 'bg-surface text-text shadow-card' : 'text-text-2 hover:text-text',
              'disabled:cursor-not-allowed disabled:text-text-3 disabled:hover:text-text-3',
            )}
          >
            {option.icon}
            {iconOnly ? null : option.label}
          </button>
        );
      })}
    </div>
  );
}
