import { useState } from 'react';
import type { Asset } from '@/backend/generated/Asset';
import type { AssetEntity } from '@/backend/generated/AssetEntity';
import type { AssetMethod } from '@/backend/generated/AssetMethod';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { parseMoney, parseScaled, scaledToText } from '@/lib/parse-input';
import { useAssetSave } from './use-assets';

const METHODS: AssetMethod[] = ['LINEAR', 'DECLINING', 'NONE'];

interface Draft {
  entity: string;
  code: string;
  label: string;
  account: string;
  inService: string;
  cost: string;
  life: string;
  method: AssetMethod;
  disposalDate: string;
  disposalPrice: string;
}

const toDraft = (a: Asset | null, entity: string): Draft => ({
  entity: a?.entity ?? entity,
  code: a?.code ?? '',
  label: a?.label ?? '',
  account: a?.account ?? '',
  inService: a?.inService ?? '',
  cost: a ? scaledToText(a.cost) : '',
  // Useful life in years, with up to two decimals (`2,5` = 30 months).
  life: a && a.method !== 'NONE' ? scaledToText(Math.round((a.lifeMonths * 100) / 12)) : '',
  method: a?.method ?? 'LINEAR',
  disposalDate: a?.disposalDate ?? '',
  disposalPrice:
    a?.disposalPrice !== null && a?.disposalPrice !== undefined ? scaledToText(a.disposalPrice) : '',
});

/** Life in years (hundredths) → whole months; `null` if it is not a whole number of months. */
function months(text: string): number | null {
  const hundredths = parseScaled(text.trim(), 2);
  if (hundredths === null || (hundredths * 12) % 100 !== 0) return null;
  return (hundredths * 12) / 100;
}

/** Form to add or edit an asset; the core validates it and journals the change. */
export function AssetEditor(props: {
  asset: Asset | null;
  entities: AssetEntity[];
  defaultEntity: string;
  onClose: () => void;
}) {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const save = useAssetSave();
  const [d, setD] = useState<Draft>(() => toDraft(props.asset, props.defaultEntity));
  const set = (patch: Partial<Draft>) => setD((s) => ({ ...s, ...patch }));
  const cost = parseMoney(d.cost.trim());
  const life = d.method === 'NONE' ? 0 : months(d.life);
  const price = d.disposalPrice.trim() === '' ? null : parseMoney(d.disposalPrice.trim());
  const priceInvalid = d.disposalPrice.trim() !== '' && price === null;
  const complete =
    d.entity !== '' &&
    d.code.trim() !== '' &&
    d.label.trim() !== '' &&
    d.account.trim() !== '' &&
    d.inService !== '';
  const canSubmit = complete && cost !== null && life !== null && !priceInvalid;
  const submit = () => {
    if (!canSubmit || cost === null || life === null) return;
    const asset: Asset = {
      entity: d.entity,
      code: d.code.trim(),
      label: d.label.trim(),
      account: d.account.trim(),
      inService: d.inService,
      cost,
      lifeMonths: life,
      method: d.method,
      disposalDate: d.disposalDate || null,
      disposalPrice: d.disposalDate ? (price ?? 0) : null,
    };
    save.mutate(
      { asset, previousCode: props.asset?.code ?? null },
      {
        onSuccess: () => {
          push({ text: t('assets.editor.saved', { asset: `${asset.code} · ${asset.label}` }) });
          props.onClose();
        },
      },
    );
  };
  const editable = props.entities.filter((e) => e.canEdit);
  return (
    <FormDialog
      open
      wide
      title={props.asset ? t('assets.editor.editTitle') : t('assets.editor.addTitle')}
      body={t('assets.editor.body')}
      submitLabel={t('assets.editor.save')}
      cancelLabel={t('settings.cancel')}
      canSubmit={canSubmit}
      pending={save.isPending}
      error={save.isError ? errorMessage(t, save.error) : null}
      testId="as-editor"
      onSubmit={submit}
      onCancel={props.onClose}
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <Field label={t('assets.editor.entity')}>
          {({ id }) => (
            <Select
              id={id}
              value={d.entity}
              disabled={props.asset !== null}
              data-testid="as-f-entity"
              onChange={(e) => set({ entity: e.target.value })}
            >
              {editable.map((e) => (
                <option key={e.entity} value={e.entity}>
                  {e.entity} · {e.name}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('assets.editor.code')}>
          {({ id }) => (
            <Input
              id={id}
              value={d.code}
              maxLength={30}
              data-testid="as-f-code"
              onChange={(e) => set({ code: e.target.value })}
            />
          )}
        </Field>
        <div className="sm:col-span-2">
          <Field label={t('assets.editor.label')}>
            {({ id }) => (
              <Input
                id={id}
                value={d.label}
                maxLength={120}
                data-testid="as-f-label"
                onChange={(e) => set({ label: e.target.value })}
              />
            )}
          </Field>
        </div>
        <Field label={t('assets.editor.account')} help={t('assets.editor.accountHelp')}>
          {({ id, describedBy }) => (
            <Input
              id={id}
              aria-describedby={describedBy}
              value={d.account}
              inputMode="numeric"
              data-testid="as-f-account"
              onChange={(e) => set({ account: e.target.value })}
            />
          )}
        </Field>
        <Field label={t('assets.editor.inService')}>
          {({ id }) => (
            <Input
              id={id}
              type="date"
              value={d.inService}
              data-testid="as-f-in-service"
              onChange={(e) => set({ inService: e.target.value })}
            />
          )}
        </Field>
        <Field
          label={t('assets.editor.cost')}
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
              data-testid="as-f-cost"
              onChange={(e) => set({ cost: e.target.value })}
            />
          )}
        </Field>
        <Field label={t('assets.editor.method')}>
          {({ id }) => (
            <Select
              id={id}
              value={d.method}
              data-testid="as-f-method"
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
                data-testid="as-f-life"
                onChange={(e) => set({ life: e.target.value })}
              />
            )}
          </Field>
        ) : null}
        <Field label={t('assets.editor.disposalDate')} help={t('assets.editor.disposalHelp')}>
          {({ id, describedBy }) => (
            <Input
              id={id}
              aria-describedby={describedBy}
              type="date"
              value={d.disposalDate}
              data-testid="as-f-disposal-date"
              onChange={(e) => set({ disposalDate: e.target.value })}
            />
          )}
        </Field>
        <Field
          label={t('assets.editor.disposalPrice')}
          error={priceInvalid ? t('assets.editor.amountInvalid') : undefined}
        >
          {({ id, describedBy, invalid }) => (
            <Input
              id={id}
              aria-describedby={describedBy}
              invalid={invalid}
              value={d.disposalPrice}
              disabled={d.disposalDate === ''}
              inputMode="decimal"
              className="text-end tabular"
              data-testid="as-f-disposal-price"
              onChange={(e) => set({ disposalPrice: e.target.value })}
            />
          )}
        </Field>
      </div>
    </FormDialog>
  );
}
