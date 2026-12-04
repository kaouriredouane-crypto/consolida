import { useState } from 'react';
import { parseScaled, scaledToText } from '@/lib/parse-input';
import { cn } from '@/lib/cn';

/** Units of the core: decimals shown for each. */
export type Unit = 'int' | 'money' | 'hours' | 'ratio' | 'count';

export const SCALE: Record<Unit, number> = { int: 0, money: 2, hours: 4, count: 4, ratio: 4 };

interface Props {
  value: number;
  unit: Unit;
  label: string;
  disabled?: boolean | undefined;
  negative?: boolean | undefined;
  onChange: (value: number) => void;
  className?: string;
  testId?: string;
}

/**
 * Number typed as text and converted to the integer unit of the core by
 * string arithmetic (no float). Ratios are typed in percent: millionths =
 * percent with 4 decimals.
 */
export function ScaledInput({ value, unit, label, disabled, negative, onChange, className, testId }: Props) {
  const scale = SCALE[unit];
  const [text, setText] = useState<string | null>(null);
  const shown = text ?? scaledToText(value, scale);
  const parsed = text === null ? value : parseScaled(text, scale, negative);
  return (
    <input
      type="text"
      inputMode="decimal"
      aria-label={label}
      aria-invalid={parsed === null}
      value={shown}
      disabled={disabled}
      data-testid={testId}
      onChange={(e) => setText(e.target.value)}
      onBlur={() => {
        if (parsed !== null && parsed !== value) onChange(parsed);
        setText(null);
      }}
      className={cn(
        'h-8 w-28 rounded-sm border bg-surface px-2 text-right tabular hover:border-text-3 focus-visible:border-accent disabled:opacity-60',
        parsed === null ? 'border-negative' : 'border-border',
        className,
      )}
    />
  );
}
