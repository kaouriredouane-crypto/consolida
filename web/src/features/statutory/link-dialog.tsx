import { useState } from 'react';
import type { BalanceEntity } from '@/backend/generated/BalanceEntity';
import type { Link } from '@/backend/generated/Link';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useCodeT } from '@/lib/i18n-helpers';
import { parseMoney, parsePercent, parseScaled, scaledToText } from '@/lib/parse-input';
import { linkLabel } from './format';

interface Props {
  /** Link being edited; `null`: a new one. */
  initial: Link | null;
  entities: BalanceEntity[];
  pending: boolean;
  error: string | null;
  onSubmit: (link: Link) => void;
  onClose: () => void;
}

/** One holding link of the register; the core validates the whole register and journals it. */
export function LinkDialog(props: Props) {
  const { t } = useCodeT();
  const first = props.entities[0]?.code ?? '';
  const second = props.entities[1]?.code ?? first;
  const init = props.initial;
  const [holder, setHolder] = useState(init?.holder ?? first);
  const [subsidiary, setSubsidiary] = useState(init?.subsidiary ?? second);
  const [interest, setInterest] = useState(init ? scaledToText(init.interestBps) : '');
  const [control, setControl] = useState(
    init && init.controlBps !== init.interestBps ? scaledToText(init.controlBps) : '',
  );
  const [joint, setJoint] = useState(init?.joint ?? false);
  const [acquired, setAcquired] = useState(init?.acquired ?? '');
  const [cost, setCost] = useState(init ? scaledToText(init.costCents) : '');
  const [equity, setEquity] = useState(init ? scaledToText(init.equityCents) : '');
  const [years, setYears] = useState(init ? String(init.goodwillYears) : '0');

  const interestBps = parsePercent(interest);
  const controlBps = control.trim() === '' ? interestBps : parsePercent(control);
  const costCents = cost.trim() === '' ? 0 : parseMoney(cost);
  const equityCents = equity.trim() === '' ? 0 : parseScaled(equity, 2, true);
  const yearsN = /^\d{1,2}$/.test(years.trim()) ? Number(years.trim()) : null;
  const badInterest = interestBps === null || interestBps < 1 || interestBps > 10_000;
  const badControl = controlBps === null || controlBps > 10_000;
  const badYears = yearsN === null || yearsN > 40;
  const canSubmit =
    holder !== '' &&
    subsidiary !== '' &&
    holder !== subsidiary &&
    !badInterest &&
    !badControl &&
    /^\d{4}-\d{2}-\d{2}$/.test(acquired) &&
    costCents !== null &&
    equityCents !== null &&
    !badYears;
  const entityOptions = props.entities.map((e) => (
    <option key={e.code} value={e.code}>
      {e.code} · {e.name}
    </option>
  ));
  return (
    <FormDialog
      open
      title={
        init ? t('statutory.dialog.editTitle', { link: linkLabel(init) }) : t('statutory.dialog.newTitle')
      }
      body={t('statutory.dialog.body')}
      submitLabel={t('statutory.dialog.submit')}
      cancelLabel={t('settings.cancel')}
      canSubmit={canSubmit}
      pending={props.pending}
      error={props.error}
      testId="sc-link-dialog"
      onCancel={props.onClose}
      onSubmit={() =>
        props.onSubmit({
          holder,
          subsidiary,
          interestBps: interestBps ?? 0,
          controlBps: controlBps ?? 0,
          joint,
          acquired,
          costCents: costCents ?? 0,
          equityCents: equityCents ?? 0,
          goodwillYears: yearsN ?? 0,
        })
      }
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <Field label={t('statutory.dialog.holder')}>
          {({ id }) => (
            <Select
              id={id}
              value={holder}
              data-testid="sc-link-holder"
              onChange={(e) => setHolder(e.target.value)}
            >
              {entityOptions}
            </Select>
          )}
        </Field>
        <Field label={t('statutory.dialog.subsidiary')}>
          {({ id }) => (
            <Select
              id={id}
              value={subsidiary}
              data-testid="sc-link-subsidiary"
              onChange={(e) => setSubsidiary(e.target.value)}
            >
              {entityOptions}
            </Select>
          )}
        </Field>
        <Field
          label={t('statutory.dialog.interest')}
          error={badInterest && interest !== '' ? t('statutory.dialog.invalidPercent') : undefined}
        >
          {({ id, describedBy, invalid }) => (
            <Input
              id={id}
              value={interest}
              inputMode="decimal"
              invalid={invalid}
              aria-describedby={describedBy}
              data-testid="sc-link-interest"
              onChange={(e) => setInterest(e.target.value)}
            />
          )}
        </Field>
        <Field
          label={t('statutory.dialog.control')}
          help={t('statutory.dialog.controlHelp')}
          error={badControl && control !== '' ? t('statutory.dialog.invalidPercent') : undefined}
        >
          {({ id, describedBy, invalid }) => (
            <Input
              id={id}
              value={control}
              inputMode="decimal"
              invalid={invalid}
              aria-describedby={describedBy}
              data-testid="sc-link-control"
              onChange={(e) => setControl(e.target.value)}
            />
          )}
        </Field>
        <Field label={t('statutory.dialog.joint')}>
          {({ id }) => (
            <Select
              id={id}
              value={joint ? 'yes' : 'no'}
              data-testid="sc-link-joint"
              onChange={(e) => setJoint(e.target.value === 'yes')}
            >
              <option value="no">{t('statutory.register.no')}</option>
              <option value="yes">{t('statutory.register.yes')}</option>
            </Select>
          )}
        </Field>
        <Field label={t('statutory.dialog.acquired')}>
          {({ id }) => (
            <Input
              id={id}
              type="date"
              value={acquired}
              data-testid="sc-link-acquired"
              onChange={(e) => setAcquired(e.target.value)}
            />
          )}
        </Field>
        <Field
          label={t('statutory.dialog.cost')}
          error={costCents === null ? t('statutory.dialog.invalidAmount') : undefined}
        >
          {({ id, describedBy, invalid }) => (
            <Input
              id={id}
              value={cost}
              inputMode="decimal"
              invalid={invalid}
              aria-describedby={describedBy}
              data-testid="sc-link-cost"
              onChange={(e) => setCost(e.target.value)}
            />
          )}
        </Field>
        <Field
          label={t('statutory.dialog.equity')}
          error={equityCents === null ? t('statutory.dialog.invalidAmount') : undefined}
        >
          {({ id, describedBy, invalid }) => (
            <Input
              id={id}
              value={equity}
              inputMode="decimal"
              invalid={invalid}
              aria-describedby={describedBy}
              data-testid="sc-link-equity"
              onChange={(e) => setEquity(e.target.value)}
            />
          )}
        </Field>
        <Field
          label={t('statutory.dialog.years')}
          help={t('statutory.dialog.yearsHelp')}
          error={badYears ? t('statutory.dialog.invalidYears') : undefined}
        >
          {({ id, describedBy, invalid }) => (
            <Input
              id={id}
              value={years}
              inputMode="numeric"
              invalid={invalid}
              aria-describedby={describedBy}
              data-testid="sc-link-years"
              onChange={(e) => setYears(e.target.value)}
            />
          )}
        </Field>
      </div>
    </FormDialog>
  );
}
