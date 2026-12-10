import { useState } from 'react';
import type { Frequency } from '@/backend/generated/Frequency';
import type { Lease } from '@/backend/generated/Lease';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useCodeT } from '@/lib/i18n-helpers';
import { parseMoney, parsePercent, scaledToText } from '@/lib/parse-input';

const FREQUENCIES: Frequency[] = ['MONTHLY', 'QUARTERLY', 'YEARLY'];

/** One lease contract; the core validates it and journals the change. */
export function LeaseDialog(props: {
  initial: Lease | null;
  entities: string[];
  pending: boolean;
  error: string | null;
  onSubmit: (l: Lease) => void;
  onClose: () => void;
}) {
  const { t } = useCodeT();
  const init = props.initial;
  const [entity, setEntity] = useState(init?.entity ?? props.entities[0] ?? '');
  const [code, setCode] = useState(init?.code ?? '');
  const [label, setLabel] = useState(init?.label ?? '');
  const [start, setStart] = useState(init?.start ?? '');
  const [months, setMonths] = useState(init ? String(init.months) : '');
  const [payment, setPayment] = useState(init ? scaledToText(init.paymentCents) : '');
  const [frequency, setFrequency] = useState<Frequency>(init?.frequency ?? 'MONTHLY');
  const [advance, setAdvance] = useState(init?.advance ?? true);
  const [rate, setRate] = useState(init ? scaledToText(init.rateBps) : '');
  const monthsN = /^\d{1,4}$/.test(months.trim()) ? Number(months.trim()) : null;
  const paymentCents = parseMoney(payment);
  const rateBps = parsePercent(rate);
  const step = frequency === 'MONTHLY' ? 1 : frequency === 'QUARTERLY' ? 3 : 12;
  const badMonths = monthsN === null || monthsN < 1 || monthsN > 1200 || monthsN % step !== 0;
  const badPayment = paymentCents === null || paymentCents <= 0;
  const badRate = rateBps === null || rateBps > 10_000;
  const canSubmit =
    entity !== '' &&
    code.trim() !== '' &&
    /^\d{4}-\d{2}-\d{2}$/.test(start) &&
    !badMonths &&
    !badPayment &&
    !badRate;
  const input = (
    value: string,
    set: (v: string) => void,
    id: string,
    describedBy: string | undefined,
    invalid: boolean,
    testId: string,
    mode: 'decimal' | 'numeric' | 'text' = 'decimal',
  ) => (
    <Input
      id={id}
      value={value}
      inputMode={mode}
      invalid={invalid}
      aria-describedby={describedBy}
      data-testid={testId}
      onChange={(e) => set(e.target.value)}
    />
  );
  return (
    <FormDialog
      open
      wide
      title={init ? t('ifrs.leaseDialog.editTitle', { code: init.code }) : t('ifrs.leaseDialog.newTitle')}
      body={t('ifrs.leaseDialog.body')}
      submitLabel={t('ifrs.leaseDialog.submit')}
      cancelLabel={t('settings.cancel')}
      canSubmit={canSubmit}
      pending={props.pending}
      error={props.error}
      testId="ifrs-lease-dialog"
      onCancel={props.onClose}
      onSubmit={() =>
        props.onSubmit({
          entity,
          code: code.trim(),
          label: label.trim(),
          start,
          months: monthsN ?? 0,
          paymentCents: paymentCents ?? 0,
          frequency,
          advance,
          rateBps: rateBps ?? 0,
        })
      }
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <Field label={t('ifrs.leases.entity')}>
          {({ id }) => (
            <Select
              id={id}
              value={entity}
              data-testid="ifrs-lease-entity"
              onChange={(e) => setEntity(e.target.value)}
            >
              {props.entities.map((e) => (
                <option key={e} value={e}>
                  {e}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('ifrs.leases.contract')}>
          {({ id, describedBy, invalid }) =>
            input(code, setCode, id, describedBy, invalid, 'ifrs-lease-code', 'text')
          }
        </Field>
        <Field label={t('ifrs.leaseDialog.label')}>
          {({ id, describedBy, invalid }) =>
            input(label, setLabel, id, describedBy, invalid, 'ifrs-lease-label', 'text')
          }
        </Field>
        <Field label={t('ifrs.leases.start')}>
          {({ id }) => (
            <Input
              id={id}
              type="date"
              value={start}
              data-testid="ifrs-lease-start"
              onChange={(e) => setStart(e.target.value)}
            />
          )}
        </Field>
        <Field label={t('ifrs.leases.frequency')}>
          {({ id }) => (
            <Select
              id={id}
              value={frequency}
              data-testid="ifrs-lease-frequency"
              onChange={(e) => setFrequency(e.target.value as Frequency)}
            >
              {FREQUENCIES.map((f) => (
                <option key={f} value={f}>
                  {t(`ifrs.frequency.${f}`)}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('ifrs.leaseDialog.timing')}>
          {({ id }) => (
            <Select
              id={id}
              value={advance ? 'advance' : 'arrears'}
              data-testid="ifrs-lease-advance"
              onChange={(e) => setAdvance(e.target.value === 'advance')}
            >
              <option value="advance">{t('ifrs.leases.advance')}</option>
              <option value="arrears">{t('ifrs.leases.arrears')}</option>
            </Select>
          )}
        </Field>
        <Field
          label={t('ifrs.leases.months')}
          help={t('ifrs.leaseDialog.monthsHelp')}
          error={badMonths && months !== '' ? t('ifrs.leaseDialog.invalidMonths') : undefined}
        >
          {({ id, describedBy, invalid }) =>
            input(months, setMonths, id, describedBy, invalid, 'ifrs-lease-months', 'numeric')
          }
        </Field>
        <Field
          label={t('ifrs.leases.payment')}
          error={badPayment && payment !== '' ? t('ifrs.leaseDialog.invalidAmount') : undefined}
        >
          {({ id, describedBy, invalid }) =>
            input(payment, setPayment, id, describedBy, invalid, 'ifrs-lease-payment')
          }
        </Field>
        <Field
          label={t('ifrs.leaseDialog.rate')}
          help={t('ifrs.leaseDialog.rateHelp')}
          error={badRate && rate !== '' ? t('ifrs.leaseDialog.invalidRate') : undefined}
        >
          {({ id, describedBy, invalid }) =>
            input(rate, setRate, id, describedBy, invalid, 'ifrs-lease-rate')
          }
        </Field>
      </div>
    </FormDialog>
  );
}
