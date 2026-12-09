import { useState } from 'react';
import type { ProvisionRuleRequest } from '@/backend/generated/ProvisionRuleRequest';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useCodeT } from '@/lib/i18n-helpers';
import { parsePercent, scaledToText } from '@/lib/parse-input';

type Kind = 'GRID' | 'EXCLUDE' | 'RATE';

interface Props {
  /** Exception being edited; a new one has an empty customer code. */
  initial: ProvisionRuleRequest;
  isNew: boolean;
  /** Entities the user may choose from, for a new exception. */
  entities: { code: string; name: string }[];
  pending: boolean;
  error: string | null;
  onSubmit: (req: ProvisionRuleRequest) => void;
  onClose: () => void;
}

/**
 * Exception of one customer: excluded, or a forced rate. Back to the grid
 * removes it. The reason is required; the core checks it and journals the change.
 */
export function RuleDialog(props: Props) {
  const { t } = useCodeT();
  const [entity, setEntity] = useState(props.initial.entity);
  const [customer, setCustomer] = useState(props.initial.customer);
  const rule = props.initial.rule;
  const [kind, setKind] = useState<Kind>(rule ? rule.kind : props.isNew ? 'EXCLUDE' : 'GRID');
  const [rate, setRate] = useState(rule?.kind === 'RATE' ? scaledToText(rule.rateBps) : '');
  const [reason, setReason] = useState(props.initial.reason);
  const bps = parsePercent(rate);
  const rateInvalid = kind === 'RATE' && (bps === null || bps > 10_000);
  const canSubmit =
    entity !== '' &&
    customer.trim() !== '' &&
    !rateInvalid &&
    (kind === 'GRID' ? rule !== null : reason.trim() !== '');
  return (
    <FormDialog
      open
      title={
        props.isNew
          ? t('receivables.rule.newTitle')
          : t('receivables.rule.editTitle', { customer: `${entity} · ${customer}` })
      }
      body={t('receivables.rule.body')}
      submitLabel={t('receivables.rule.submit')}
      cancelLabel={t('settings.cancel')}
      canSubmit={canSubmit}
      pending={props.pending}
      error={props.error}
      testId="rc-rule-dialog"
      onCancel={props.onClose}
      onSubmit={() =>
        props.onSubmit({
          entity,
          customer: customer.trim(),
          rule:
            kind === 'GRID'
              ? null
              : kind === 'EXCLUDE'
                ? { kind: 'EXCLUDE' }
                : { kind: 'RATE', rateBps: bps ?? 0 },
          reason: kind === 'GRID' ? '' : reason.trim(),
        })
      }
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        {props.isNew ? (
          <>
            <Field label={t('receivables.aging.entity')}>
              {({ id }) => (
                <Select
                  id={id}
                  value={entity}
                  data-testid="rc-rule-entity"
                  onChange={(e) => setEntity(e.target.value)}
                >
                  {props.entities.map((e) => (
                    <option key={e.code} value={e.code}>
                      {e.code} · {e.name}
                    </option>
                  ))}
                </Select>
              )}
            </Field>
            <Field label={t('receivables.rule.customer')}>
              {({ id }) => (
                <Input
                  id={id}
                  value={customer}
                  data-testid="rc-rule-customer"
                  onChange={(e) => setCustomer(e.target.value)}
                />
              )}
            </Field>
          </>
        ) : null}
        <Field label={t('receivables.rule.kind')}>
          {({ id }) => (
            <Select
              id={id}
              value={kind}
              data-testid="rc-rule-kind"
              onChange={(e) => setKind(e.target.value as Kind)}
            >
              {props.isNew ? null : <option value="GRID">{t('receivables.rule.grid')}</option>}
              <option value="EXCLUDE">{t('receivables.rule.exclude')}</option>
              <option value="RATE">{t('receivables.rule.rate')}</option>
            </Select>
          )}
        </Field>
        {kind === 'RATE' ? (
          <Field
            label={t('receivables.rule.rateLabel')}
            error={rateInvalid && rate !== '' ? t('receivables.errors.rate') : undefined}
          >
            {({ id, describedBy, invalid }) => (
              <Input
                id={id}
                value={rate}
                inputMode="decimal"
                invalid={invalid}
                aria-describedby={describedBy}
                data-testid="rc-rule-rate"
                onChange={(e) => setRate(e.target.value)}
              />
            )}
          </Field>
        ) : null}
        {kind === 'GRID' ? null : (
          <div className="sm:col-span-2">
            <Field label={t('receivables.rule.reason')} help={t('receivables.rule.reasonHelp')}>
              {({ id, describedBy }) => (
                <Input
                  id={id}
                  value={reason}
                  maxLength={500}
                  aria-describedby={describedBy}
                  data-testid="rc-rule-reason"
                  onChange={(e) => setReason(e.target.value)}
                />
              )}
            </Field>
          </div>
        )}
      </div>
    </FormDialog>
  );
}
