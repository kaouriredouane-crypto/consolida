import { useState } from 'react';
import type { IfrsDividendEntity } from '@/backend/generated/IfrsDividendEntity';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { formatBps, formatMoney } from '@/lib/format';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { parseMoney, scaledToText } from '@/lib/parse-input';
import { useIfrsDividendSave } from './use-ifrs-statements';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';

/** The dividend declared by one entity: entered, changed or removed by group control. */
export function DividendRow(props: {
  version: string;
  entity: IfrsDividendEntity;
  cents: number | null;
  canEdit: boolean;
}) {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const save = useIfrsDividendSave();
  const e = props.entity;
  const [text, setText] = useState(props.cents === null ? '' : scaledToText(props.cents));
  const value = text.trim() === '' ? null : parseMoney(text);
  const invalid = text.trim() !== '' && (value === null || value < 0);
  const dirty = value !== props.cents;
  const send = (cents: number | null) =>
    save.mutate(
      { version: props.version, entity: e.entity, cents },
      {
        onSuccess: () =>
          push({
            text: t(cents === null ? 'ifrsStatements.dividends.removed' : 'ifrsStatements.dividends.saved'),
          }),
        onError: (err) => push({ text: errorMessage(t, err) }),
      },
    );
  const commit = () => {
    if (dirty && !invalid) send(value);
  };
  const share = e.parent ? t('ifrsStatements.dividends.parent') : formatBps(e.minorityBps);
  return (
    <tr className="border-t border-border hover:bg-surface-2" data-testid={`is-dividend-${e.entity}`}>
      <th scope="row" className="min-w-48 px-3 py-2 text-start font-medium">
        {e.name}
        <span className="ms-2 text-caption text-text-3">{e.entity}</span>
      </th>
      <td className={`${CELL} text-text-2`}>{share}</td>
      {props.canEdit ? (
        <td className="px-3 py-2 text-end">
          <span className="inline-flex flex-col items-end gap-1">
            <Input
              value={text}
              inputMode="decimal"
              invalid={invalid}
              disabled={save.isPending}
              aria-label={t('ifrsStatements.dividends.amountLabel', { entity: e.name })}
              aria-describedby={invalid ? `is-dividend-error-${e.entity}` : undefined}
              className="h-8 w-36 text-end tabular"
              data-testid={`is-dividend-input-${e.entity}`}
              onChange={(ev) => setText(ev.target.value)}
              onKeyDown={(ev) => {
                if (ev.key === 'Enter') commit();
              }}
            />
            {invalid ? (
              <span id={`is-dividend-error-${e.entity}`} className="text-caption text-negative-text">
                {t('ifrsStatements.dividends.invalid')}
              </span>
            ) : null}
          </span>
        </td>
      ) : (
        <td className={CELL}>{props.cents === null ? '—' : formatMoney(props.cents)}</td>
      )}
      <td className="px-3 py-2 text-end">
        {props.canEdit ? (
          <span className="inline-flex gap-2">
            <Button
              size="sm"
              variant="secondary"
              disabled={!dirty || invalid || save.isPending}
              data-testid={`is-dividend-save-${e.entity}`}
              onClick={commit}
            >
              {t('ifrsStatements.dividends.save')}
            </Button>
            {props.cents !== null ? (
              <Button
                size="sm"
                variant="ghost"
                disabled={save.isPending}
                data-testid={`is-dividend-remove-${e.entity}`}
                onClick={() => send(null)}
              >
                {t('ifrsStatements.dividends.remove')}
              </Button>
            ) : null}
          </span>
        ) : null}
      </td>
    </tr>
  );
}
