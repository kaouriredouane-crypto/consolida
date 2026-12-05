import { useState } from 'react';
import { Field, Input } from '@/components/ui/field';
import { parseScaled, scaledToText } from '@/lib/parse-input';

interface Props {
  label: string;
  help?: string | undefined;
  value: number | null;
  onChange: (v: number | null) => void;
  onValidity: (ok: boolean) => void;
  testId: string;
  /** Negative values allowed (a target result can be a loss). */
  signed?: boolean;
}

/**
 * Optional decimal typed by the user, stored with 2 decimals (basis points,
 * cents, hundredths): empty means « none ».
 */
export function OptionalNumber({ label, help, value, onChange, onValidity, testId, signed = true }: Props) {
  const [text, setText] = useState(value === null ? '' : scaledToText(value));
  const parsed = text.trim() ? parseScaled(text, 2, signed) : null;
  const invalid = text.trim() !== '' && parsed === null;
  return (
    <Field label={label} help={help}>
      {(p) => (
        <Input
          id={p.id}
          aria-describedby={p.describedBy}
          inputMode="decimal"
          className="text-end tabular"
          value={text}
          invalid={invalid}
          data-testid={testId}
          onChange={(e) => {
            const next = e.target.value;
            setText(next);
            const v = next.trim() ? parseScaled(next, 2, signed) : null;
            const ok = !next.trim() || v !== null;
            onValidity(ok);
            if (ok) onChange(v);
          }}
        />
      )}
    </Field>
  );
}
