import { ImageUp, RotateCcw, Trash2 } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { HoldingSettings } from '@/backend/generated/HoldingSettings';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { Field, Input, Select } from '@/components/ui/field';
import { BrandMark } from '@/components/layout/brand-mark';
import { applyAccent, parseHex } from '@/lib/color';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { readPreference } from '@/lib/preferences';
import { restoreAccent } from '@/features/auth/project-gate';
import { useProjectStatus } from '@/project/use-project';
import { useSaveHolding } from './use-settings';

/** Logo files accepted (the core checks the data URL again). */
const LOGO_TYPES = ['image/png', 'image/svg+xml'];
const LOGO_MAX_BYTES = 360_000;
const DEFAULT_ACCENT = '#1F3A5C';

function readAsDataUrl(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result));
    reader.onerror = () => reject(new Error('read'));
    reader.readAsDataURL(file);
  });
}

/** Holding identity and project options (EX-P01, EX-SEC03, EX-P13). */
export function HoldingSection({ holding, canEdit }: { holding: HoldingSettings; canEdit: boolean }) {
  const { t } = useCodeT();
  const [draft, setDraft] = useState<HoldingSettings>(holding);
  const [logoError, setLogoError] = useState<string | null>(null);
  const fileInput = useRef<HTMLInputElement>(null);
  const save = useSaveHolding();
  const disabled = !canEdit;
  const status = useProjectStatus().data;
  // A previewed colour that was not saved is dropped when leaving the page.
  useEffect(() => () => restoreAccent(status), [status]);

  const previewAccent = (hex: string | null) => {
    setDraft({ ...draft, accent: hex });
    applyAccent(hex ?? readPreference('accent'));
  };
  const pickLogo = async (file: File | undefined) => {
    setLogoError(null);
    if (!file) return;
    if (!LOGO_TYPES.includes(file.type)) return setLogoError(t('settings.holding.logoType'));
    if (file.size > LOGO_MAX_BYTES) return setLogoError(t('settings.holding.logoSize'));
    setDraft({ ...draft, logo: await readAsDataUrl(file) });
  };

  return (
    <form
      className="grid grid-cols-1 gap-6 xl:grid-cols-2"
      data-testid="section-holding"
      onSubmit={(e) => {
        e.preventDefault();
        save.mutate(draft);
      }}
    >
      <Card aria-labelledby="holding-identity">
        <CardHeader
          titleId="holding-identity"
          title={t('settings.holding.identity')}
          subtitle={t('settings.holding.identityHint')}
        />
        <CardBody className="flex flex-col gap-5">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-[1fr_120px]">
            <Field label={t('settings.holding.name')}>
              {(p) => (
                <Input
                  id={p.id}
                  value={draft.holdingName}
                  maxLength={120}
                  disabled={disabled}
                  onChange={(e) => setDraft({ ...draft, holdingName: e.target.value })}
                  data-testid="holding-name"
                />
              )}
            </Field>
            <Field label={t('settings.holding.currency')}>
              {(p) => (
                <Input
                  id={p.id}
                  value={draft.currency}
                  maxLength={3}
                  disabled={disabled}
                  onChange={(e) => setDraft({ ...draft, currency: e.target.value.toUpperCase() })}
                />
              )}
            </Field>
          </div>
          <div className="flex flex-col gap-1.5">
            <span className="text-small font-medium">{t('settings.holding.logo')}</span>
            <div className="flex items-center gap-4">
              <div className="grid size-16 place-items-center overflow-hidden rounded-md border border-border bg-surface-2">
                {draft.logo ? (
                  <img src={draft.logo} alt={t('settings.holding.logoAlt')} className="max-h-14 max-w-14" />
                ) : (
                  <BrandMark className="size-10" />
                )}
              </div>
              {canEdit ? (
                <div className="flex flex-wrap gap-2">
                  <Button variant="secondary" size="sm" onClick={() => fileInput.current?.click()}>
                    <ImageUp aria-hidden="true" />
                    {t('settings.holding.logoPick')}
                  </Button>
                  {draft.logo ? (
                    <Button variant="ghost" size="sm" onClick={() => setDraft({ ...draft, logo: null })}>
                      <Trash2 aria-hidden="true" />
                      {t('settings.holding.logoRemove')}
                    </Button>
                  ) : null}
                  <input
                    ref={fileInput}
                    type="file"
                    accept=".png,.svg,image/png,image/svg+xml"
                    className="sr-only"
                    tabIndex={-1}
                    aria-label={t('settings.holding.logoPick')}
                    data-testid="holding-logo-input"
                    onChange={(e) => void pickLogo(e.target.files?.[0])}
                  />
                </div>
              ) : null}
            </div>
            <p className={logoError ? 'text-caption text-negative' : 'text-caption text-text-2'}>
              {logoError ?? t('settings.holding.logoHelp')}
            </p>
          </div>
          <div className="flex flex-col gap-1.5">
            <label htmlFor="holding-accent" className="text-small font-medium">
              {t('settings.holding.accent')}
            </label>
            <div className="flex items-center gap-3">
              <input
                id="holding-accent"
                type="color"
                disabled={disabled}
                value={draft.accent ?? DEFAULT_ACCENT}
                onChange={(e) => parseHex(e.target.value) && previewAccent(e.target.value)}
                className="h-9 w-14 cursor-pointer rounded-sm border border-border bg-surface p-1"
                data-testid="holding-accent"
              />
              <span className="font-mono text-small text-text-2">
                {draft.accent ?? t('settings.holding.accentDefault')}
              </span>
              {canEdit && draft.accent ? (
                <Button variant="ghost" size="sm" onClick={() => previewAccent(null)}>
                  <RotateCcw aria-hidden="true" />
                  {t('settings.holding.accentReset')}
                </Button>
              ) : null}
            </div>
            <p className="text-caption text-text-2">{t('settings.holding.accentHelp')}</p>
          </div>
        </CardBody>
      </Card>
      <Card aria-labelledby="holding-options">
        <CardHeader titleId="holding-options" title={t('settings.holding.options')} />
        <CardBody className="flex flex-col gap-5">
          <Field label={t('settings.holding.idle')} help={t('settings.holding.idleHelp')}>
            {(p) => (
              <Input
                id={p.id}
                type="number"
                min={1}
                max={240}
                className="w-32 text-end tabular"
                disabled={disabled}
                value={String(draft.idleMinutes)}
                onChange={(e) => setDraft({ ...draft, idleMinutes: Math.trunc(Number(e.target.value)) || 0 })}
                data-testid="holding-idle"
              />
            )}
          </Field>
          <Field label={t('settings.holding.unmapped')} help={t('settings.holding.unmappedHelp')}>
            {(p) => (
              <Select
                id={p.id}
                disabled={disabled}
                value={draft.unmappedPolicy}
                onChange={(e) => setDraft({ ...draft, unmappedPolicy: e.target.value })}
                data-testid="holding-unmapped"
              >
                {['BLOCK', 'TO_CLASSIFY'].map((v) => (
                  <option key={v} value={v}>
                    {t(`settings.unmappedPolicies.${v as 'BLOCK' | 'TO_CLASSIFY'}`)}
                  </option>
                ))}
              </Select>
            )}
          </Field>
          {save.error ? (
            <p role="alert" className="text-small text-negative" data-testid="form-error">
              {errorMessage(t, save.error)}
            </p>
          ) : null}
          {canEdit ? (
            <div className="mt-auto flex justify-end">
              <Button type="submit" disabled={save.isPending} data-testid="holding-save">
                {t('settings.save')}
              </Button>
            </div>
          ) : null}
        </CardBody>
      </Card>
    </form>
  );
}
