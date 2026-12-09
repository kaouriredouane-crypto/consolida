import { useState } from 'react';
import type { AssetMethod } from '@/backend/generated/AssetMethod';
import type { Investment } from '@/backend/generated/Investment';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { parseMoney, parsePercent, parseScaled, scaledToText } from '@/lib/parse-input';
import { ScheduleField, scheduleTotal, type ScheduleRow } from './schedule-field';
import { percent, useInvestmentSave } from './use-investments';

const METHODS: AssetMethod[] = ['LINEAR', 'DECLINING', 'NONE'];

interface Draft {
  code: string;
  label: string;
  account: string;
  inService: string;
  cost: string;
  life: string;
  method: AssetMethod;
  /** Empty: the rate of the entity. */
  vat: string;
  schedule: ScheduleRow[];
}

const toDraft = (i: Investment | null): Draft => ({
  code: i?.code ?? '',
  label: i?.label ?? '',
  account: i?.account ?? '',
  inService: i?.inService ?? '',
  cost: i ? scaledToText(i.cost) : '',
  life: i && i.method !== 'NONE' ? scaledToText(Math.round((i.lifeMonths * 100) / 12)) : '',
  method: i?.method ?? 'LINEAR',
  vat: i?.vatBps !== null && i?.vatBps !== undefined ? scaledToText(i.vatBps) : '',
  schedule: (i?.schedule ?? []).map((p) => ({ period: p.period, share: scaledToText(p.bps) })),
});

/** Life in years (hundredths) → whole months; `null` if it is not a whole number of months. */
function months(text: string): number | null {
  const hundredths = parseScaled(text.trim(), 2);
  if (hundredths === null || (hundredths * 12) % 100 !== 0) return null;
  return (hundredths * 12) / 100;
}

/** Form to add or edit a planned investment; the core validates it and journals the change. */
export function ProjectEditor(props: {
  investment: Investment | null;
  version: string;
  entity: string;
  entityVatBps: number;
  onClose: () => void;
}) {
  const { t, locale } = useCodeT();
  const push = useToasts((s) => s.push);
  const save = useInvestmentSave();
  const [d, setD] = useState<Draft>(() => toDraft(props.investment));
  const set = (patch: Partial<Draft>) => setD((s) => ({ ...s, ...patch }));
  const cost = parseMoney(d.cost.trim());
  const life = d.method === 'NONE' ? 0 : months(d.life);
  const vat = d.vat.trim() === '' ? null : parsePercent(d.vat.trim());
  const vatInvalid = d.vat.trim() !== '' && (vat === null || vat > 10_000);
  const total = scheduleTotal(d.schedule);
  const scheduleOk = d.schedule.length === 0 || total === 10_000;
  const complete =
    d.code.trim() !== '' && d.label.trim() !== '' && d.account.trim() !== '' && d.inService !== '';
  const canSubmit = complete && cost !== null && life !== null && !vatInvalid && scheduleOk;
  const submit = () => {
    if (!canSubmit || cost === null || life === null) return;
    const investment: Investment = {
      version: props.version,
      entity: props.entity,
      code: d.code.trim(),
      label: d.label.trim(),
      account: d.account.trim(),
      inService: d.inService,
      cost,
      lifeMonths: life,
      method: d.method,
      vatBps: vat,
      schedule: d.schedule.map((r) => ({ period: r.period, bps: parsePercent(r.share.trim()) ?? 0 })),
    };
    save.mutate(
      { investment, previousCode: props.investment?.code ?? null },
      {
        onSuccess: () => {
          push({
            text: t('investments.editor.saved', { project: `${investment.code} · ${investment.label}` }),
          });
          props.onClose();
        },
      },
    );
  };
  const text = (key: keyof Draft, label: string, extra: Record<string, unknown> = {}) => (
    <Field label={label}>
      {({ id }) => (
        <Input
          id={id}
          value={d[key] as string}
          data-testid={`iv-f-${key}`}
          onChange={(e) => set({ [key]: e.target.value } as Partial<Draft>)}
          {...extra}
        />
      )}
    </Field>
  );
  return (
    <FormDialog
      open
      wide
      title={props.investment ? t('investments.editor.editTitle') : t('investments.editor.addTitle')}
      body={t('investments.editor.body', { version: props.version, entity: props.entity })}
      submitLabel={t('investments.editor.save')}
      cancelLabel={t('settings.cancel')}
      canSubmit={canSubmit}
      pending={save.isPending}
      error={save.isError ? errorMessage(t, save.error) : null}
      testId="iv-editor"
      onSubmit={submit}
      onCancel={props.onClose}
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        {text('code', t('investments.editor.code'), { maxLength: 30 })}
        {text('label', t('investments.editor.label'), { maxLength: 120 })}
        <Field label={t('assets.editor.account')} help={t('assets.editor.accountHelp')}>
          {({ id, describedBy }) => (
            <Input
              id={id}
              aria-describedby={describedBy}
              value={d.account}
              inputMode="numeric"
              data-testid="iv-f-account"
              onChange={(e) => set({ account: e.target.value })}
            />
          )}
        </Field>
        {text('inService', t('assets.editor.inService'), { type: 'date' })}
        <Field
          label={t('investments.editor.cost')}
          error={d.cost !== '' && cost === null ? t('assets.editor.amountInvalid') : undefined}
        >
          {({ id, describedBy, invalid }) => (
            <Input
              id={id}
              aria-describedby={describedBy}
              invalid={invalid}
              value={d.cost}
              inputMode="decimal"
              className="text-end tabular"
              data-testid="iv-f-cost"
              onChange={(e) => set({ cost: e.target.value })}
            />
          )}
        </Field>
        <Field
          label={t('investments.editor.vat')}
          help={t('investments.editor.vatHelp', { rate: percent(props.entityVatBps, locale) })}
          error={vatInvalid ? t('investments.editor.vatInvalid') : undefined}
        >
          {({ id, describedBy, invalid }) => (
            <Input
              id={id}
              aria-describedby={describedBy}
              invalid={invalid}
              value={d.vat}
              inputMode="decimal"
              placeholder={percent(props.entityVatBps, locale)}
              className="text-end tabular"
              data-testid="iv-f-vat"
              onChange={(e) => set({ vat: e.target.value })}
            />
          )}
        </Field>
        <Field label={t('assets.editor.method')}>
          {({ id }) => (
            <Select
              id={id}
              value={d.method}
              data-testid="iv-f-method"
              onChange={(e) => set({ method: e.target.value as AssetMethod })}
            >
              {METHODS.map((m) => (
                <option key={m} value={m}>
                  {t(`assets.methods.${m}`)}
                </option>
              ))}
            </Select>
          )}
        </Field>
        {d.method !== 'NONE' ? (
          <Field
            label={t('assets.editor.life')}
            help={t('assets.editor.lifeHelp')}
            error={d.life !== '' && life === null ? t('assets.editor.lifeInvalid') : undefined}
          >
            {({ id, describedBy, invalid }) => (
              <Input
                id={id}
                aria-describedby={describedBy}
                invalid={invalid}
                value={d.life}
                inputMode="decimal"
                data-testid="iv-f-life"
                onChange={(e) => set({ life: e.target.value })}
              />
            )}
          </Field>
        ) : null}
        <ScheduleField rows={d.schedule} inService={d.inService} onChange={(schedule) => set({ schedule })} />
      </div>
    </FormDialog>
  );
}
