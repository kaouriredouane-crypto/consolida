import { Copy, FolderOpen, KeyRound, Printer } from 'lucide-react';
import { useState } from 'react';
import { getBackend } from '@/backend';
import type { ProjectMode } from '@/backend/generated/ProjectMode';
import { Button } from '@/components/ui/button';
import { Field, Input, Select } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import type { Draft } from './create-wizard';
import { PasswordField } from './password-field';

interface StepProps {
  draft: Draft;
  update: (patch: Partial<Draft>) => void;
}

export function ProjectStep({ draft, update, needsFile }: StepProps & { needsFile: boolean }) {
  const { t } = useCodeT();
  const modes: { value: ProjectMode; title: string; hint: string }[] = [
    { value: 'FULL', title: t('create.modeFull'), hint: t('create.modeFullHint') },
    { value: 'PEDAGOGY', title: t('create.modePedagogy'), hint: t('create.modePedagogyHint') },
  ];
  const choose = async () => {
    const name = await (await getBackend()).chooseNewProject();
    if (name) update({ fileName: name });
  };
  return (
    <div className="flex flex-col gap-5">
      <Field label={t('create.file')} help={t('create.fileHint')}>
        {(p) => (
          <div className="flex items-center gap-2">
            <Input
              id={p.id}
              aria-describedby={p.describedBy}
              readOnly
              value={needsFile ? (draft.fileName ?? '') : t('create.memoryFile')}
            />
            {needsFile ? (
              <Button variant="secondary" onClick={() => void choose()}>
                <FolderOpen aria-hidden="true" />
                {t('create.chooseFile')}
              </Button>
            ) : null}
          </div>
        )}
      </Field>
      <Field label={t('create.holding')}>
        {(p) => (
          <Input
            id={p.id}
            data-testid="create-holding"
            value={draft.holdingName}
            maxLength={80}
            onChange={(e) => update({ holdingName: e.target.value })}
          />
        )}
      </Field>
      <fieldset>
        <legend className="mb-1.5 text-small font-medium">{t('create.mode')}</legend>
        <div role="radiogroup" className="grid gap-3 sm:grid-cols-2">
          {modes.map((m) => (
            <button
              key={m.value}
              type="button"
              role="radio"
              aria-checked={draft.mode === m.value}
              onClick={() => update({ mode: m.value })}
              className={cn(
                'rounded-md border p-3 text-start',
                draft.mode === m.value ? 'border-accent bg-accent-soft' : 'border-border hover:bg-surface-2',
              )}
            >
              <span className="block text-body font-semibold">{m.title}</span>
              <span className="block text-small text-text-2">{m.hint}</span>
            </button>
          ))}
        </div>
      </fieldset>
      <div className="grid gap-5 sm:grid-cols-2">
        <Field label={t('create.currency')}>
          {(p) => (
            <Select id={p.id} value={draft.currency} onChange={(e) => update({ currency: e.target.value })}>
              {['MAD', 'EUR', 'USD', 'XOF', 'TND', 'DZD'].map((c) => (
                <option key={c}>{c}</option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('create.language')}>
          {(p) => (
            <Select id={p.id} value={draft.language} onChange={(e) => update({ language: e.target.value })}>
              <option value="fr">Français</option>
              <option value="en">English</option>
            </Select>
          )}
        </Field>
      </div>
    </div>
  );
}

export function AdminStep({ draft, update }: StepProps) {
  const { t } = useCodeT();
  return (
    <div className="flex max-w-lg flex-col gap-5">
      <div className="grid gap-5 sm:grid-cols-2">
        <Field label={t('create.login')} help={t('create.loginHint')}>
          {(p) => (
            <Input
              id={p.id}
              aria-describedby={p.describedBy}
              data-testid="create-login"
              autoComplete="username"
              value={draft.adminLogin}
              onChange={(e) => update({ adminLogin: e.target.value })}
            />
          )}
        </Field>
        <Field label={t('create.displayName')}>
          {(p) => (
            <Input
              id={p.id}
              data-testid="create-name"
              value={draft.adminName}
              maxLength={80}
              onChange={(e) => update({ adminName: e.target.value })}
            />
          )}
        </Field>
      </div>
      <PasswordField
        label={t('create.password')}
        value={draft.password}
        onChange={(v) => update({ password: v })}
        autoComplete="new-password"
        gauge
        testId="create-password"
      />
      <PasswordField
        label={t('create.confirm')}
        value={draft.confirm}
        onChange={(v) => update({ confirm: v })}
        autoComplete="new-password"
        testId="create-confirm"
        error={draft.confirm && draft.confirm !== draft.password ? t('create.mismatch') : undefined}
      />
    </div>
  );
}

/** EX-F03: shown once, with « Imprimer » and a mandatory confirmation. */
export function RecoveryStep({
  recoveryKey,
  holding,
  onFinish,
}: {
  recoveryKey: string;
  holding: string;
  onFinish: () => void;
}) {
  const { t, locale } = useCodeT();
  const push = useToasts((s) => s.push);
  const [kept, setKept] = useState(false);
  const groups = recoveryKey.split('-');
  const date = new Intl.DateTimeFormat(locale, { dateStyle: 'long' }).format(new Date());
  return (
    <div className="flex flex-col gap-5">
      <div className="flex items-start gap-3">
        <span className="grid size-10 shrink-0 place-items-center rounded-sm bg-warning/12 text-warning-text">
          <KeyRound className="size-5" aria-hidden="true" />
        </span>
        <div>
          <h2 className="text-h2 font-semibold">{t('create.recoveryTitle')}</h2>
          <p className="mt-1 text-small text-text-2">{t('create.recoveryBody')}</p>
        </div>
      </div>
      <div className="print-sheet rounded-md border border-border bg-surface-2 p-5">
        <p className="print-only mb-4 text-h2 font-semibold">{t('create.printTitle')}</p>
        <p className="print-only mb-4 text-small">{t('create.printProject', { name: holding, date })}</p>
        <p
          className="grid grid-cols-3 gap-x-4 gap-y-2 font-mono text-h3 font-semibold tracking-wider sm:grid-cols-5"
          data-testid="recovery-key"
        >
          {groups.map((g, i) => (
            <span key={i}>{g}</span>
          ))}
        </p>
      </div>
      <div className="flex flex-wrap gap-2">
        <Button variant="secondary" onClick={() => window.print()}>
          <Printer aria-hidden="true" />
          {t('create.print')}
        </Button>
        <Button
          variant="secondary"
          onClick={() =>
            void navigator.clipboard?.writeText(recoveryKey).then(() => push({ text: t('create.copied') }))
          }
        >
          <Copy aria-hidden="true" />
          {t('create.copy')}
        </Button>
      </div>
      <label className="flex items-start gap-3 rounded-md border border-border p-3 text-body">
        <input
          type="checkbox"
          className="mt-0.5 size-4 accent-[var(--accent)]"
          checked={kept}
          onChange={(e) => setKept(e.target.checked)}
          data-testid="recovery-kept"
        />
        {t('create.kept')}
      </label>
      <div className="flex justify-end">
        <Button disabled={!kept} onClick={onFinish} data-testid="create-finish">
          {t('create.finish')}
        </Button>
      </div>
    </div>
  );
}
