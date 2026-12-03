import { Bookmark } from 'lucide-react';
import { Input } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { useWizard } from './store';

/**
 * Step 9 option: save the settings of steps 2 to 5 as a named profile,
 * proposed again for a file with the same header (EX-I11).
 */
export function ProfileSave({
  enabled,
  name,
  onEnabled,
  onName,
  disabled,
}: {
  enabled: boolean;
  name: string;
  onEnabled: (v: boolean) => void;
  onName: (v: string) => void;
  disabled: boolean;
}) {
  const { t } = useCodeT();
  const applied = useWizard((s) => s.profile);
  return (
    <fieldset className="rounded-md border border-border p-4" disabled={disabled}>
      <legend className="sr-only">{t('import.profiles.saveLegend')}</legend>
      <label className="flex items-start gap-3 text-small">
        <input
          type="checkbox"
          className="mt-0.5 size-4 accent-[var(--accent)]"
          checked={enabled}
          onChange={(e) => {
            onEnabled(e.target.checked);
            if (e.target.checked && !name) onName(applied ?? '');
          }}
          data-testid="import-profile-save"
        />
        <span>
          <span className="flex items-center gap-1.5 font-medium">
            <Bookmark className="size-4 text-accent" aria-hidden="true" />
            {t('import.profiles.save')}
          </span>
          <span className="mt-0.5 block text-text-2">{t('import.profiles.saveHint')}</span>
        </span>
      </label>
      {enabled ? (
        <Input
          className="mt-3 max-w-sm"
          aria-label={t('import.profiles.name')}
          placeholder={t('import.profiles.namePlaceholder')}
          value={name}
          maxLength={60}
          onChange={(e) => onName(e.target.value)}
          data-testid="import-profile-name"
        />
      ) : null}
    </fieldset>
  );
}
