import { useState } from 'react';
import { Field, Input } from '@/components/ui/field';
import { parseScaled, scaledToText } from '@/lib/parse-input';

/**
 * Number typed as text and kept in the integer units of the core
 * (`scale` decimals): reports `null` while the text is invalid or out of
 * `[min, max]`.
 */
export function ScaledField(props: {
  label: string;
  help?: string;
  error: string;
  value: number | null;
  scale: number;
  min?: number;
  max: number;
  disabled: boolean;
  testId: string;
  onValue: (v: number | null) => void;
}) {
  const [text, setText] = useState(props.value === null ? '' : scaledToText(props.value, props.scale));
  const parsed = text.trim() === '' ? null : parseScaled(text, props.scale);
  const bad = text.trim() !== '' && (parsed === null || parsed < (props.min ?? 0) || parsed > props.max);
  return (
    <Field label={props.label} help={props.help} error={bad ? props.error : undefined}>
      {({ id, describedBy, invalid }) => (
        <Input
          id={id}
          value={text}
          inputMode="decimal"
          disabled={props.disabled}
          invalid={invalid}
          aria-describedby={describedBy}
          data-testid={props.testId}
          onChange={(e) => {
            const next = e.target.value;
            setText(next);
            const v = next.trim() === '' ? null : parseScaled(next, props.scale);
            props.onValue(v !== null && v >= (props.min ?? 0) && v <= props.max ? v : null);
          }}
        />
      )}
    </Field>
  );
}
