import { useState } from 'react';
import type { Account } from '@/backend/generated/Account';
import { Field, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { ScaledInput } from '@/features/pedagogy/hypotheses/scaled-input';
import { useCodeT } from '@/lib/i18n-helpers';

/** Adds an account of the chart that the entity has not used yet. */
export function AddAccountDialog(props: {
  open: boolean;
  accounts: Account[];
  onAdd: (a: Account) => void;
  onClose: () => void;
}) {
  const { t, i18n } = useCodeT();
  const [code, setCode] = useState('');
  const chosen = props.accounts.find((a) => a.code === code) ?? props.accounts[0];
  return (
    <FormDialog
      open={props.open}
      title={t('globalBudget.add.title')}
      body={t('globalBudget.add.body')}
      submitLabel={t('globalBudget.add.submit')}
      cancelLabel={t('settings.cancel')}
      canSubmit={chosen !== undefined}
      testId="gb-add-dialog"
      onSubmit={() => {
        if (chosen) props.onAdd(chosen);
        setCode('');
      }}
      onCancel={props.onClose}
    >
      <Field label={t('globalBudget.add.account')}>
        {({ id }) => (
          <Select
            id={id}
            value={chosen?.code ?? ''}
            data-testid="gb-add-account"
            onChange={(e) => setCode(e.target.value)}
          >
            {props.accounts.map((a) => (
              <option key={a.code} value={a.code}>
                {a.code} · {i18n.language === 'en' ? a.labelEn : a.labelFr}
              </option>
            ))}
          </Select>
        )}
      </Field>
    </FormDialog>
  );
}

/** « Reprendre la référence + x % » on every account. */
export function UpliftDialog(props: {
  open: boolean;
  pending: boolean;
  onApply: (bps: number) => void;
  onClose: () => void;
}) {
  const { t } = useCodeT();
  const [bps, setBps] = useState(0);
  return (
    <FormDialog
      open={props.open}
      title={t('globalBudget.uplift.title')}
      body={t('globalBudget.uplift.body')}
      submitLabel={t('globalBudget.uplift.submit')}
      cancelLabel={t('settings.cancel')}
      canSubmit
      pending={props.pending}
      testId="gb-uplift-dialog"
      onSubmit={() => props.onApply(bps)}
      onCancel={props.onClose}
    >
      <div className="flex flex-col gap-1.5">
        <span className="text-small font-medium text-text">{t('globalBudget.uplift.rate')}</span>
        <ScaledInput
          value={bps}
          unit="money"
          negative
          label={t('globalBudget.uplift.rate')}
          onChange={setBps}
          testId="gb-uplift-rate"
        />
        <p className="text-caption text-text-2">{t('globalBudget.uplift.help')}</p>
      </div>
    </FormDialog>
  );
}
