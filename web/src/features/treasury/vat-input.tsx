import { useState } from 'react';
import { Input } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { parsePercent, scaledToText } from '@/lib/parse-input';
import { useTreasurySetVat } from './use-treasury';

/** VAT rate of an entity, saved when the field is left or Enter is pressed. */
export function VatInput(props: { entity: string; name: string; vatBps: number }) {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const save = useTreasurySetVat();
  const initial = scaledToText(props.vatBps);
  const [text, setText] = useState(initial);
  const bps = parsePercent(text);
  const invalid = bps === null || bps > 10_000;
  const commit = () => {
    if (invalid || bps === props.vatBps) return;
    save.mutate(
      { entity: props.entity, vatBps: bps },
      {
        onSuccess: () => push({ text: t('treasury.vat.saved', { entity: props.name }) }),
        onError: (e) => {
          push({ text: errorMessage(t, e) });
          setText(initial);
        },
      },
    );
  };
  return (
    <span className="inline-flex items-center justify-end gap-1">
      <Input
        value={text}
        inputMode="decimal"
        invalid={invalid}
        aria-label={t('treasury.vat.label', { entity: props.name })}
        className="h-8 w-20 text-end tabular"
        data-testid={`tr-vat-${props.entity}`}
        disabled={save.isPending}
        onChange={(e) => setText(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.key === 'Enter') commit();
          if (e.key === 'Escape') setText(initial);
        }}
      />
      <span className="text-text-3">%</span>
    </span>
  );
}
