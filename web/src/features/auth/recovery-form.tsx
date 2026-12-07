import { useMutation } from '@tanstack/react-query';
import { KeyRound, Loader2, UserRound } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import type { ProjectStatus } from '@/backend';
import type { RecoveryAdmin } from '@/backend/generated/RecoveryAdmin';
import { Button } from '@/components/ui/button';
import { Field, Input } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { errorCode, errorMessage, retryAfterMs } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, useStatusMutation } from '@/project/use-project';
import { PasswordField } from './password-field';
import { useCountdown } from './use-countdown';

/**
 * Emergency access (EX-SEC03): the recovery key first shows the project's
 * administrators — a forgotten login is found here — then sets a new
 * password for the one chosen.
 */
export function RecoveryForm({ label, onBack }: { label: string; onBack: () => void }) {
  const { t } = useCodeT();
  const [recoveryKey, setRecoveryKey] = useState('');
  const [admins, setAdmins] = useState<RecoveryAdmin[] | null>(null);
  const [login, setLogin] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [blockedUntil, setBlockedUntil] = useState(0);
  const seconds = useCountdown(blockedUntil);

  const onError = (e: unknown) => {
    const wait = retryAfterMs(e);
    if (wait > 0) setBlockedUntil(Date.now() + wait);
  };
  const find = useMutation({
    mutationFn: () => rpc<RecoveryAdmin[]>({ cmd: 'recoveryAdmins', args: { recoveryKey } }),
    onSuccess: (list) => {
      setAdmins(list);
      setLogin(list.length === 1 ? (list[0]?.login ?? '') : '');
    },
    onError,
  });
  const recover = useStatusMutation(() =>
    rpc<ProjectStatus>({ cmd: 'recover', args: { login, recoveryKey, newPassword } }),
  );
  const busy = find.isPending || recover.isPending;
  const error = admins ? recover.error : find.error;

  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (seconds > 0) return;
    if (admins) recover.mutate(undefined, { onError });
    else find.mutate();
  };

  const message = (() => {
    if (!error) return null;
    if (seconds > 0) return t('login.wait', { seconds: String(seconds) });
    return errorCode(error) === 'AUTH_FAILED' ? t('login.recoveryKeyFailed') : errorMessage(t, error);
  })();

  return (
    <form
      onSubmit={submit}
      className="rounded-lg border border-border bg-surface p-6 shadow-card"
      data-testid="recovery-form"
    >
      <div className="flex items-center gap-3">
        <span className="grid size-10 place-items-center rounded-sm bg-accent-soft text-accent">
          <KeyRound className="size-5" aria-hidden="true" />
        </span>
        <div className="min-w-0">
          <h1 className="text-h2 font-semibold">{t('login.recoveryTitle')}</h1>
          <p className="truncate text-small text-text-2">{label}</p>
        </div>
      </div>
      <div className="mt-5 flex flex-col gap-4">
        <Field label={t('login.recoveryKey')} help={t('login.recoveryKeyHint')}>
          {(p) => (
            <Input
              id={p.id}
              aria-describedby={p.describedBy}
              className="font-mono"
              data-testid="recovery-key-input"
              value={recoveryKey}
              readOnly={admins !== null}
              onChange={(e) => setRecoveryKey(e.target.value)}
              placeholder="ABCD-EFGH-…"
            />
          )}
        </Field>
        {admins ? <AdminChoice admins={admins} login={login} onChoose={setLogin} /> : null}
        {admins && admins.length > 0 ? (
          <PasswordField
            label={t('login.newPassword')}
            value={newPassword}
            onChange={setNewPassword}
            autoComplete="new-password"
            testId="recovery-password"
            gauge
          />
        ) : null}
        {message ? (
          <p role="alert" className="text-small text-negative" data-testid="recovery-error">
            {message}
          </p>
        ) : null}
        <Button
          type="submit"
          className="h-10"
          disabled={busy || seconds > 0 || (admins ? !login || !newPassword : !recoveryKey.trim())}
          data-testid="recovery-submit"
        >
          {busy ? <Loader2 className="animate-spin" aria-hidden="true" /> : null}
          {busy ? t('login.checking') : admins ? t('login.recover') : t('login.recoveryFind')}
        </Button>
      </div>
      <div className="mt-4 flex flex-wrap items-center justify-between gap-2 text-small">
        <button type="button" className="text-accent hover:underline" onClick={onBack}>
          {t('login.back')}
        </button>
        {admins ? (
          <button
            type="button"
            className="text-text-2 hover:text-text"
            onClick={() => {
              setAdmins(null);
              setLogin('');
            }}
          >
            {t('login.recoveryOtherKey')}
          </button>
        ) : null}
      </div>
    </form>
  );
}

function AdminChoice({
  admins,
  login,
  onChoose,
}: {
  admins: RecoveryAdmin[];
  login: string;
  onChoose: (login: string) => void;
}) {
  const { t } = useCodeT();
  if (admins.length === 0) {
    return <p className="text-small text-warning-text">{t('login.recoveryNoAdmin')}</p>;
  }
  return (
    <fieldset>
      <legend className="mb-1 text-small font-medium">{t('login.recoveryAdmins')}</legend>
      <p className="mb-2 text-caption text-text-2">{t('login.recoveryAdminsHint')}</p>
      <div role="radiogroup" className="flex flex-col gap-2" data-testid="recovery-admins">
        {admins.map((a) => {
          const active = a.login === login;
          return (
            <label
              key={a.login}
              className={cn(
                'flex cursor-pointer items-center gap-3 rounded-md border px-3 py-2 transition-colors',
                'focus-within:ring-2 focus-within:ring-accent/40',
                active ? 'border-accent bg-accent-soft' : 'border-border bg-surface hover:bg-surface-2',
              )}
            >
              <input
                type="radio"
                name="recovery-admin"
                className="sr-only"
                checked={active}
                onChange={() => onChoose(a.login)}
              />
              <UserRound
                className={cn('size-4 shrink-0', active ? 'text-accent' : 'text-text-3')}
                aria-hidden="true"
              />
              <span className="min-w-0">
                <span className="block font-mono text-small font-medium">{a.login}</span>
                <span className="block truncate text-caption text-text-2">{a.displayName}</span>
              </span>
            </label>
          );
        })}
      </div>
    </fieldset>
  );
}
