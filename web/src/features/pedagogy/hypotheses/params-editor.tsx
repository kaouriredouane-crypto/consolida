import { useCodeT } from '@/lib/i18n-helpers';
import type { Field } from './param-fields';
import { ScaledInput } from './scaled-input';

interface Props<M> {
  model: M;
  fields: Field<M>[];
  disabled: boolean;
  onChange: (model: M) => void;
}

const SUFFIX = { int: '', money: 'MAD', hours: 'h', count: '', ratio: '%' } as const;

/** Parameters of the workbook, one line each. */
export function ParamsEditor<M>({ model, fields, disabled, onChange }: Props<M>) {
  const { tc } = useCodeT();
  return (
    <div className="grid grid-cols-1 gap-x-8 gap-y-2 lg:grid-cols-2" data-testid="hyp-params">
      {fields.map((f) => {
        const label = tc(`pedagogy.export.params.${f.key}`);
        return (
          <div key={f.key} className="flex items-center justify-between gap-3 border-b border-border py-1.5">
            <span className="text-small text-text">{label}</span>
            <span className="flex items-center gap-2">
              <ScaledInput
                value={f.get(model)}
                unit={f.unit}
                label={label}
                negative={f.negative}
                disabled={disabled}
                testId={`hyp-param-${f.key}`}
                onChange={(v) => onChange(f.set(model, v))}
              />
              <span className="w-8 text-caption text-text-3">{SUFFIX[f.unit]}</span>
            </span>
          </div>
        );
      })}
    </div>
  );
}
