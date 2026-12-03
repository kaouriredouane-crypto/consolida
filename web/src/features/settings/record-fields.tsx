import { useState } from 'react';
import { Field, Input, Select } from '@/components/ui/field';
import { parseMoney, parsePercent, scaledToText } from '@/lib/parse-input';

export interface Option {
  value: string;
  label: string;
}

/** Description of one form field; the value lives in the record `T`. */
export type FieldSpec<T> = {
  name: keyof T & string;
  label: string;
  help?: string;
  /** Not editable once the record exists (part of its key). */
  locked?: boolean;
  /** Whole-width field (default: half width from 640 px). */
  wide?: boolean;
} & (
  | { type: 'text'; maxLength?: number; optional?: boolean; upper?: boolean; mono?: boolean }
  | { type: 'select'; options: Option[]; optional?: boolean; emptyLabel?: string }
  | { type: 'int'; min?: number; max?: number }
  | { type: 'percent' }
  | { type: 'money' }
  | { type: 'check' }
  | { type: 'multi'; options: Option[] }
);

type Values = Record<string, unknown>;

/** Names of the fields holding a malformed number (save is disabled). */
export function useValidity() {
  const [invalid, setInvalid] = useState<Set<string>>(new Set());
  const setValidity = (name: string, ok: boolean) =>
    setInvalid((prev) => {
      const next = new Set(prev);
      if (ok) next.delete(name);
      else next.add(name);
      return next;
    });
  return { invalid, setValidity, resetValidity: () => setInvalid(new Set()) };
}

/** Text input holding a decimal typed by the user, stored as integer units. */
function ScaledInput({
  id,
  value,
  parse,
  onChange,
  onValidity,
  testId,
}: {
  id: string;
  value: number;
  parse: (s: string) => number | null;
  onChange: (v: number) => void;
  onValidity: (ok: boolean) => void;
  testId: string;
}) {
  const [text, setText] = useState(scaledToText(value));
  const invalid = parse(text) === null;
  return (
    <Input
      id={id}
      inputMode="decimal"
      className="text-end tabular"
      value={text}
      invalid={invalid}
      data-testid={testId}
      onChange={(e) => {
        setText(e.target.value);
        const parsed = parse(e.target.value);
        onValidity(parsed !== null);
        if (parsed !== null) onChange(parsed);
      }}
    />
  );
}

/**
 * Generic form fields of a reference record. Validation messages come from
 * the core on save; only malformed numbers are flagged while typing.
 */
export function RecordFields<T>({
  fields,
  value,
  isNew,
  onChange,
  onValidity,
}: {
  fields: FieldSpec<T>[];
  value: T;
  isNew: boolean;
  onChange: (next: T) => void;
  onValidity: (name: string, ok: boolean) => void;
}) {
  const values = value as unknown as Values;
  const set = (name: string, v: unknown) => onChange({ ...values, [name]: v } as T);
  return (
    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
      {fields.map((f) => {
        const disabled = Boolean(f.locked && !isNew);
        const testId = `field-${f.name}`;
        const span = f.wide || f.type === 'multi' || f.type === 'check' ? 'sm:col-span-2' : '';
        if (f.type === 'check') {
          return (
            <label key={f.name} className={`flex items-center gap-2 text-body ${span}`}>
              <input
                type="checkbox"
                className="size-4 accent-[var(--accent)]"
                checked={Boolean(values[f.name])}
                onChange={(e) => set(f.name, e.target.checked)}
                data-testid={testId}
              />
              {f.label}
            </label>
          );
        }
        if (f.type === 'multi') {
          const selected = new Set((values[f.name] as string[] | undefined) ?? []);
          return (
            <fieldset key={f.name} className={span} data-testid={testId}>
              <legend className="mb-1.5 text-small font-medium text-text">{f.label}</legend>
              <div className="grid grid-cols-2 gap-1.5 rounded-sm border border-border p-3">
                {f.options.map((o) => (
                  <label key={o.value} className="flex items-center gap-2 text-small">
                    <input
                      type="checkbox"
                      className="size-4 accent-[var(--accent)]"
                      checked={selected.has(o.value)}
                      onChange={(e) => {
                        const next = new Set(selected);
                        if (e.target.checked) next.add(o.value);
                        else next.delete(o.value);
                        set(
                          f.name,
                          f.options.map((x) => x.value).filter((x) => next.has(x)),
                        );
                      }}
                    />
                    <span className="truncate">{o.label}</span>
                  </label>
                ))}
              </div>
            </fieldset>
          );
        }
        return (
          <div key={f.name} className={span}>
            <Field label={f.label} help={f.help}>
              {(p) => {
                switch (f.type) {
                  case 'select':
                    return (
                      <Select
                        id={p.id}
                        aria-describedby={p.describedBy}
                        disabled={disabled}
                        value={(values[f.name] as string | null) ?? ''}
                        onChange={(e) => set(f.name, f.optional && !e.target.value ? null : e.target.value)}
                        data-testid={testId}
                      >
                        {f.optional ? <option value="">{f.emptyLabel ?? '—'}</option> : null}
                        {f.options.map((o) => (
                          <option key={o.value} value={o.value}>
                            {o.label}
                          </option>
                        ))}
                      </Select>
                    );
                  case 'int':
                    return (
                      <Input
                        id={p.id}
                        type="number"
                        min={f.min}
                        max={f.max}
                        className="text-end tabular"
                        disabled={disabled}
                        value={String(values[f.name] ?? 0)}
                        onChange={(e) => set(f.name, Math.trunc(Number(e.target.value)) || 0)}
                        data-testid={testId}
                      />
                    );
                  case 'percent':
                  case 'money':
                    return (
                      <ScaledInput
                        id={p.id}
                        value={Number(values[f.name] ?? 0)}
                        parse={f.type === 'money' ? parseMoney : parsePercent}
                        onChange={(v) => set(f.name, v)}
                        onValidity={(ok) => onValidity(f.name, ok)}
                        testId={testId}
                      />
                    );
                  default:
                    return (
                      <Input
                        id={p.id}
                        aria-describedby={p.describedBy}
                        disabled={disabled}
                        maxLength={f.maxLength ?? 120}
                        className={f.mono ? 'font-mono' : undefined}
                        value={(values[f.name] as string | null) ?? ''}
                        onChange={(e) => {
                          const v = f.upper ? e.target.value.toUpperCase() : e.target.value;
                          set(f.name, f.optional && !v.trim() ? null : v);
                        }}
                        data-testid={testId}
                      />
                    );
                }
              }}
            </Field>
          </div>
        );
      })}
    </div>
  );
}
