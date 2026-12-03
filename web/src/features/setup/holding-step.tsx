import { useState } from 'react';
import type { HoldingSettings } from '@/backend/generated/HoldingSettings';
import { Button } from '@/components/ui/button';
import { Field, Input } from '@/components/ui/field';
import { useSaveHolding } from '@/features/settings/use-settings';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';

/** Step 1: holding name and consolidation currency. */
export function HoldingStep({ holding }: { holding: HoldingSettings }) {
  const { t } = useCodeT();
  const [draft, setDraft] = useState(holding);
  const save = useSaveHolding();
  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(e) => {
        e.preventDefault();
        save.mutate(draft);
      }}
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-[1fr_120px]">
        <Field label={t('settings.holding.name')}>
          {(p) => (
            <Input
              id={p.id}
              value={draft.holdingName}
              maxLength={120}
              onChange={(e) => setDraft({ ...draft, holdingName: e.target.value })}
              data-testid="setup-holding-name"
            />
          )}
        </Field>
        <Field label={t('settings.holding.currency')}>
          {(p) => (
            <Input
              id={p.id}
              value={draft.currency}
              maxLength={3}
              onChange={(e) => setDraft({ ...draft, currency: e.target.value.toUpperCase() })}
            />
          )}
        </Field>
      </div>
      <p className="text-small text-text-2">{t('setup.holdingHint')}</p>
      {save.error ? (
        <p role="alert" className="text-small text-negative">
          {errorMessage(t, save.error)}
        </p>
      ) : null}
      <Button type="submit" variant="secondary" className="self-start" disabled={save.isPending}>
        {t('settings.save')}
      </Button>
    </form>
  );
}
