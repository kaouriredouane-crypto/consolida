import { useState } from 'react';
import type { BillingView } from '@/backend/generated/BillingView';
import type { Payment } from '@/backend/generated/Payment';
import type { PaymentMode } from '@/backend/generated/PaymentMode';
import type { PaymentSaveRequest } from '@/backend/generated/PaymentSaveRequest';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { money, shortDate } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { parseMoney, scaledToText } from '@/lib/parse-input';
import { useFilters } from '@/stores/filters';
import { PAYMENT_MODES } from './format';

interface Props {
  view: BillingView;
  /** `null`: a new receipt. */
  payment: Payment | null;
  pending: boolean;
  error: string | null;
  onSubmit: (req: PaymentSaveRequest) => void;
  onClose: () => void;
}

/** Records a receipt; set against the oldest open invoices, or as the user splits it. */
export function PaymentDialog({ view, payment, pending, error, onSubmit, onClose }: Props) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const [customer, setCustomer] = useState(
    payment?.customer ?? view.customers.find((c) => c.customer.active)?.customer.code ?? '',
  );
  const [date, setDate] = useState(payment?.date ?? view.today);
  const [amount, setAmount] = useState(payment ? scaledToText(payment.amount) : '');
  const [mode, setMode] = useState<PaymentMode>(payment?.mode ?? 'TRANSFER');
  const [reference, setReference] = useState(payment?.reference ?? '');
  const [bank, setBank] = useState(payment?.bank ?? '');
  const [manual, setManual] = useState(payment !== null && payment.allocations.length > 0);
  const mine = (n: string) => payment?.allocations.find((a) => a.invoice === n)?.amount ?? 0;
  const [split, setSplit] = useState<Record<string, string>>(() =>
    Object.fromEntries((payment?.allocations ?? []).map((a) => [a.invoice, scaledToText(a.amount)])),
  );
  // Open items of the customer, with what this receipt already settles given back.
  const open = view.openItems
    .filter((o) => o.customer === customer)
    .map((o) => ({ ...o, open: o.open + mine(o.number) }))
    .filter((o) => o.open > 0);
  const cents = parseMoney(amount);
  const parts = Object.entries(split)
    .filter(([n, v]) => v.trim() !== '' && open.some((o) => o.number === n))
    .map(([invoice, v]) => ({ invoice, amount: parseMoney(v) }));
  const valid = parts.every((p) => p.amount !== null && p.amount > 0);
  const canSubmit =
    customer !== '' && /^\d{4}-\d{2}-\d{2}$/.test(date) && cents !== null && cents > 0 && (!manual || valid);
  const customers = view.customers.filter((c) => c.customer.active || c.customer.code === customer);
  return (
    <FormDialog
      open
      wide
      title={payment ? t('billing.payment.editTitle') : t('billing.payment.newTitle')}
      body={t('billing.payment.body')}
      submitLabel={t('billing.save')}
      cancelLabel={t('settings.cancel')}
      canSubmit={canSubmit}
      pending={pending}
      error={error}
      testId="bl-payment-dialog"
      onCancel={onClose}
      onSubmit={() =>
        onSubmit({
          payment: {
            entity: view.entity,
            id: payment?.id ?? '',
            date,
            customer,
            amount: cents ?? 0,
            mode,
            reference,
            bank,
            allocations: manual ? parts.map((p) => ({ invoice: p.invoice, amount: p.amount ?? 0 })) : [],
          },
          autoAllocate: !manual,
        })
      }
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
        <Field label={t('billing.document.customer')}>
          {({ id }) => (
            <Select
              id={id}
              value={customer}
              data-testid="bl-payment-customer"
              onChange={(e) => setCustomer(e.target.value)}
            >
              {customers.map(({ customer: c }) => (
                <option key={c.code} value={c.code}>
                  {c.code === c.name ? c.code : `${c.code} · ${c.name}`}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('billing.payment.date')}>
          {({ id }) => (
            <Input
              id={id}
              type="date"
              value={date}
              data-testid="bl-payment-date"
              onChange={(e) => setDate(e.target.value)}
            />
          )}
        </Field>
        <Field label={t('billing.payment.amount')}>
          {({ id }) => (
            <Input
              id={id}
              inputMode="decimal"
              value={amount}
              invalid={amount !== '' && cents === null}
              data-testid="bl-payment-amount"
              onChange={(e) => setAmount(e.target.value)}
            />
          )}
        </Field>
        <Field label={t('billing.payment.mode')}>
          {({ id }) => (
            <Select
              id={id}
              value={mode}
              data-testid="bl-payment-mode"
              onChange={(e) => setMode(e.target.value as PaymentMode)}
            >
              {PAYMENT_MODES.map((m) => (
                <option key={m} value={m}>
                  {t(`billing.modes.${m}`)}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('billing.payment.reference')}>
          {({ id }) => (
            <Input
              id={id}
              value={reference}
              maxLength={500}
              data-testid="bl-payment-reference"
              onChange={(e) => setReference(e.target.value)}
            />
          )}
        </Field>
        <Field label={t('billing.payment.bank')} help={t('billing.payment.bankHelp')}>
          {({ id, describedBy }) => (
            <Input
              id={id}
              inputMode="numeric"
              value={bank}
              maxLength={10}
              aria-describedby={describedBy}
              data-testid="bl-payment-bank"
              onChange={(e) => setBank(e.target.value.replace(/\D/g, ''))}
            />
          )}
        </Field>
      </div>
      <fieldset className="mt-4 flex flex-col gap-2">
        <legend className="text-small font-medium text-text">{t('billing.payment.allocation')}</legend>
        <label className="flex items-center gap-2 text-small">
          <input
            type="radio"
            checked={!manual}
            data-testid="bl-payment-auto"
            onChange={() => setManual(false)}
          />
          {t('billing.payment.auto')}
        </label>
        <label className="flex items-center gap-2 text-small">
          <input
            type="radio"
            checked={manual}
            data-testid="bl-payment-manual"
            onChange={() => setManual(true)}
          />
          {t('billing.payment.manual')}
        </label>
        {manual ? (
          open.length === 0 ? (
            <p className="text-small text-text-3">{t('billing.payment.nothingOpen')}</p>
          ) : (
            <ul className="flex flex-col gap-2" data-testid="bl-payment-split">
              {open.map((o) => (
                <li key={o.number} className="grid grid-cols-[1fr_auto_8rem] items-center gap-3 text-small">
                  <span className="font-mono">
                    {o.number}
                    <span className="ms-2 font-sans text-caption text-text-3">{shortDate(o.due)}</span>
                  </span>
                  <span className="tabular text-text-2">{money(o.open, unit)}</span>
                  <Input
                    inputMode="decimal"
                    className="h-8 text-end"
                    value={split[o.number] ?? ''}
                    aria-label={t('billing.payment.splitFor', { number: o.number })}
                    data-testid={`bl-payment-split-${o.number}`}
                    onChange={(e) => setSplit((s) => ({ ...s, [o.number]: e.target.value }))}
                  />
                </li>
              ))}
            </ul>
          )
        ) : null}
      </fieldset>
    </FormDialog>
  );
}
