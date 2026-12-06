import { CheckCircle2, History, Plus, XCircle } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { errorMessage } from '@/lib/errors';
import { formatInteger, formatMoney, formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { ProfileSave } from './profile-save';
import { useDrivers, useWizard, type ImportMode } from './store';
import { discardImport, useCommit } from './use-import';

/** Step 9: add or replace, then write the batch. */
export function CommitStep({
  currency,
  canCommit,
  onHistory,
}: {
  currency: string;
  canCommit: boolean;
  onHistory: () => void;
}) {
  const { t, locale } = useCodeT();
  const { check, config, mode, setMode, done } = useWizard();
  const commit = useCommit();
  const drivers = useDrivers();
  const [profileName, setProfileName] = useState('');
  const [saveProfile, setSaveProfile] = useState(false);
  if (done) {
    return (
      <div className="flex flex-col items-center gap-4 py-8 text-center" data-testid="import-done">
        <CheckCircle2 className="size-12 text-positive" aria-hidden="true" />
        <h2 className="text-h2 font-semibold">{t('import.commit.doneTitle', { id: String(done.id) })}</h2>
        <p className="max-w-md text-small text-text-2">
          {drivers
            ? t('import.commit.doneBodyDrivers', {
                facts: formatInteger(done.facts),
                replaced: formatInteger(done.summary.replaced),
              })
            : t('import.commit.doneBody', {
                facts: formatInteger(done.facts),
                total: formatMoney(done.summary.totalCents, currency),
                replaced: formatInteger(done.summary.replaced),
              })}
        </p>
        <div className="flex flex-wrap justify-center gap-2">
          <Button variant="secondary" onClick={onHistory}>
            <History aria-hidden="true" />
            {t('import.commit.history')}
          </Button>
          <Button onClick={() => void discardImport()} data-testid="import-again">
            <Plus aria-hidden="true" />
            {t('import.commit.again')}
          </Button>
        </div>
      </div>
    );
  }
  if (!check || !config) return null;
  const period = (p: string | undefined) => (p ? formatPeriod(p, locale, 'short') : '—');
  const rows: [string, string][] = [
    [t('import.commit.records'), formatInteger(check.records)],
    [t('import.commit.versions'), check.versions.join(', ') || '—'],
    [t('import.commit.entities'), check.entities.join(', ') || '—'],
    [t('import.commit.bus'), check.bus.join(', ') || '—'],
    [
      t('import.commit.periods'),
      `${period(check.periods[0])} → ${period(check.periods[check.periods.length - 1])}`,
    ],
  ];
  if (!drivers) rows.push([t('import.commit.total'), formatMoney(check.importedTotal, currency)]);
  const modes: { value: ImportMode; label: string }[] = [
    { value: 'ADD', label: t('import.commit.ADD') },
    { value: 'REPLACE', label: t('import.commit.REPLACE') },
  ];
  return (
    <div className="flex flex-col gap-5">
      <div>
        <h2 className="text-h2 font-semibold">{t('import.commit.title')}</h2>
        <p className="mt-1 text-small text-text-2">{t('import.commit.subtitle')}</p>
      </div>
      <dl
        className="grid gap-x-6 gap-y-2 rounded-md border border-border p-4 text-small sm:grid-cols-[auto_1fr]"
        data-testid="import-summary"
      >
        {rows.map(([k, v]) => (
          <div key={k} className="contents">
            <dt className="text-text-2">{k}</dt>
            <dd className="font-medium tabular">{v}</dd>
          </div>
        ))}
      </dl>
      <div className="flex flex-col gap-2">
        <SegmentedControl
          label={t('import.commit.mode')}
          value={mode}
          options={modes}
          onChange={setMode}
          testId="import-mode"
        />
        <p className="text-small text-text-2">{t(`import.commit.${mode}_hint`)}</p>
      </div>
      <ProfileSave
        enabled={saveProfile}
        name={profileName}
        onEnabled={setSaveProfile}
        onName={setProfileName}
        disabled={!canCommit}
      />
      {check.blocking ? (
        <p
          role="alert"
          className="flex items-center gap-2 rounded-md bg-negative/10 px-4 py-3 text-small text-negative-text"
          data-testid="import-blocking"
        >
          <XCircle className="size-4 shrink-0" aria-hidden="true" />
          {t('import.commit.blocking')}
        </p>
      ) : null}
      {commit.isError ? (
        <p role="alert" className="text-small text-negative" data-testid="import-commit-error">
          {errorMessage(t, commit.error)}
        </p>
      ) : null}
      <div>
        <Button
          disabled={
            !canCommit ||
            check.blocking ||
            check.records === 0 ||
            commit.isPending ||
            (saveProfile && !profileName.trim())
          }
          onClick={() => commit.mutate({ config, mode, profile: saveProfile ? profileName.trim() : null })}
          data-testid="import-commit"
        >
          <CheckCircle2 aria-hidden="true" />
          {commit.isPending
            ? t('import.commit.pending')
            : t('import.commit.button', { count: formatInteger(check.records) })}
        </Button>
      </div>
    </div>
  );
}
