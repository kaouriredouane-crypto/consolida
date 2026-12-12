import { useState } from 'react';
import type { Customer } from '@/backend/generated/Customer';
import type { CustomerSaveRequest } from '@/backend/generated/CustomerSaveRequest';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { VAT_RATES } from './format';

interface Props {
  entity: string;
  /** `null`: a new customer. */
  customer: Customer | null;
  pending: boolean;
  error: string | null;
  onSubmit: (req: CustomerSaveRequest) => void;
  onClose: () => void;
}

const blank = (entity: string): Customer => ({
  entity,
  code: '',
  name: '',
  business: true,
  ice: '',
  taxId: '',
  tradeRegister: '',
  address: '',
  email: '',
  termsDays: 60,
  defaultVatBps: 2000,
  active: true,
});

/** Creates or changes a customer; the core checks the ICE and the legal terms (law 69-21). */
export function CustomerDialog({ entity, customer, pending, error, onSubmit, onClose }: Props) {
  const { t } = useCodeT();
  const [c, setC] = useState<Customer>(customer ?? blank(entity));
  const [terms, setTerms] = useState(String(c.termsDays));
  const set = <K extends keyof Customer>(k: K, v: Customer[K]) => setC((x) => ({ ...x, [k]: v }));
  const termsDays = /^\d{1,4}$/.test(terms.trim()) ? Number(terms.trim()) : null;
  const text = (k: 'name' | 'ice' | 'taxId' | 'tradeRegister' | 'address' | 'email', wide = false) => (
    <div className={wide ? 'sm:col-span-2' : undefined}>
      <Field label={t(`billing.customer.${k}`)}>
        {({ id }) => (
          <Input
            id={id}
            value={c[k]}
            maxLength={k === 'ice' ? 15 : 500}
            data-testid={`bl-customer-${k}`}
            onChange={(e) => set(k, e.target.value)}
          />
        )}
      </Field>
    </div>
  );
  return (
    <FormDialog
      open
      wide
      title={
        customer ? t('billing.customer.editTitle', { code: customer.code }) : t('billing.customer.newTitle')
      }
      body={t('billing.customer.body')}
      submitLabel={t('billing.save')}
      cancelLabel={t('settings.cancel')}
      canSubmit={c.code.trim() !== '' && c.name.trim() !== '' && termsDays !== null}
      pending={pending}
      error={error}
      testId="bl-customer-dialog"
      onCancel={onClose}
      onSubmit={() => onSubmit({ customer: { ...c, termsDays: termsDays ?? 0 }, create: customer === null })}
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <Field label={t('billing.customer.code')}>
          {({ id }) => (
            <Input
              id={id}
              value={c.code}
              maxLength={20}
              disabled={customer !== null}
              data-testid="bl-customer-code"
              onChange={(e) => set('code', e.target.value.toUpperCase())}
            />
          )}
        </Field>
        {text('name')}
        <Field label={t('billing.customer.kind')}>
          {({ id }) => (
            <Select
              id={id}
              value={c.business ? 'B' : 'P'}
              data-testid="bl-customer-kind"
              onChange={(e) => set('business', e.target.value === 'B')}
            >
              <option value="B">{t('billing.customer.business')}</option>
              <option value="P">{t('billing.customer.person')}</option>
            </Select>
          )}
        </Field>
        <Field label={t('billing.customer.terms')} help={t('billing.customer.termsHelp')}>
          {({ id, describedBy }) => (
            <Input
              id={id}
              inputMode="numeric"
              value={terms}
              invalid={termsDays === null}
              aria-describedby={describedBy}
              data-testid="bl-customer-terms"
              onChange={(e) => setTerms(e.target.value)}
            />
          )}
        </Field>
        {text('ice')}
        {text('taxId')}
        {text('tradeRegister')}
        <Field label={t('billing.customer.vat')}>
          {({ id }) => (
            <Select
              id={id}
              value={c.defaultVatBps}
              data-testid="bl-customer-vat"
              onChange={(e) => set('defaultVatBps', Number(e.target.value))}
            >
              {VAT_RATES.map((r) => (
                <option key={r} value={r}>
                  {r === 0 ? t('billing.vatExempt') : formatBps(r)}
                </option>
              ))}
            </Select>
          )}
        </Field>
        {text('address', true)}
        {text('email')}
        <label className="flex items-center gap-2 self-end pb-2 text-small text-text">
          <input
            type="checkbox"
            checked={c.active}
            data-testid="bl-customer-active"
            onChange={(e) => set('active', e.target.checked)}
          />
          {t('billing.customer.active')}
        </label>
      </div>
    </FormDialog>
  );
}
