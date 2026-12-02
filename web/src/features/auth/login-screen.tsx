import { Loader2, Lock } from 'lucide-react';
import { useEffect, useState, type FormEvent } from 'react';
import type { ProjectStatus } from '@/backend';
import { Button } from '@/components/ui/button';
import { Field, Input } from '@/components/ui/field';
import { errorCode, errorMessage, retryAfterMs } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, useStatusMutation } from '@/project/use-project';
import { useSessionMemo } from './session-memo';
import { AuthLayout } from './auth-layout';
import { PasswordField } from './password-field';

const DEMO_PASSWORD = 'Atlas-Demo-2026!';
const DEMO_LOGINS = ['admin', 'cg.groupe', 'ctrl.ua', 'direction', 'auditeur'];

function useCountdown(until: number) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (until <= Date.now()) return;
    const timer = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(timer);
  }, [until]);
  return Math.max(0, Math.ceil((until - now) / 1000));
}

/** Login (= unlocking the user's envelope) and emergency recovery. */
export function LoginScreen({ status }: { status: ProjectStatus }) {
  const { t } = useCodeT();
  const memo = useSessionMemo();
  const [mode, setMode] = useState<'login' | 'recover'>('login');
  const [login, setLogin] = useState(memo.lastLogin ?? '');
  const [password, setPassword] = useState('');
  const [recoveryKey, setRecoveryKey] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [blockedUntil, setBlockedUntil] = useState(0);
  const seconds = useCountdown(blockedUntil);
  const isDemo = status.label === 'demo';

  const onError = (e: unknown) => {
    const wait = retryAfterMs(e);
    if (wait > 0) setBlockedUntil(Date.now() + wait);
  };
  const signIn = useStatusMutation(() => rpc<ProjectStatus>({ cmd: 'login', args: { login, password } }));
  const recover = useStatusMutation(() =>
    rpc<ProjectStatus>({ cmd: 'recover', args: { login, recoveryKey, newPassword } }),
  );
  const close = useStatusMutation(() => rpc<ProjectStatus>({ cmd: 'close' }));
  const busy = signIn.isPending || recover.isPending;
  const error = mode === 'login' ? signIn.error : recover.error;

  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (seconds > 0) return;
    memo.setLastLogin(login);
    if (mode === 'login') signIn.mutate(undefined, { onError, onSuccess: () => setPassword('') });
    else recover.mutate(undefined, { onError });
  };

  const message = (() => {
    if (!error) return null;
    if (seconds > 0) return t('login.wait', { seconds: String(seconds) });
    return errorCode(error) === 'AUTH_FAILED' ? t('login.failed') : errorMessage(t, error);
  })();

  return (
    <AuthLayout>
      <form
        onSubmit={submit}
        className="rounded-lg border border-border bg-surface p-6 shadow-card"
        data-testid="login-form"
      >
        <div className="flex items-center gap-3">
          <span className="grid size-10 place-items-center rounded-sm bg-accent-soft text-accent">
            <Lock className="size-5" aria-hidden="true" />
          </span>
          <div className="min-w-0">
            <h1 className="text-h2 font-semibold">
              {mode === 'login' ? t('login.title') : t('login.recoveryTitle')}
            </h1>
            <p className="truncate text-small text-text-2">{isDemo ? t('welcome.demo') : status.label}</p>
          </div>
        </div>
        {memo.idleLocked && mode === 'login' ? (
          <p className="mt-4 rounded-sm bg-warning/10 px-3 py-2 text-small text-warning-text">
            {t('login.lockedIdle')}
          </p>
        ) : null}
        <div className="mt-5 flex flex-col gap-4">
          <Field label={mode === 'login' ? t('create.login') : t('login.recoveryLogin')}>
            {(p) => (
              <Input
                id={p.id}
                data-testid="login-user"
                autoComplete="username"
                value={login}
                onChange={(e) => setLogin(e.target.value)}
              />
            )}
          </Field>
          {mode === 'login' ? (
            <PasswordField
              label={t('create.password')}
              value={password}
              onChange={setPassword}
              autoComplete="current-password"
              testId="login-password"
            />
          ) : (
            <>
              <Field label={t('login.recoveryKey')}>
                {(p) => (
                  <Input
                    id={p.id}
                    className="font-mono"
                    value={recoveryKey}
                    onChange={(e) => setRecoveryKey(e.target.value)}
                    placeholder="ABCD-EFGH-…"
                  />
                )}
              </Field>
              <PasswordField
                label={t('login.newPassword')}
                value={newPassword}
                onChange={setNewPassword}
                autoComplete="new-password"
                gauge
              />
            </>
          )}
          {message ? (
            <p role="alert" className="text-small text-negative" data-testid="login-error">
              {message}
            </p>
          ) : null}
          <Button
            type="submit"
            className="h-10"
            disabled={busy || seconds > 0 || !login}
            data-testid="login-submit"
          >
            {busy ? <Loader2 className="animate-spin" aria-hidden="true" /> : null}
            {busy ? t('login.checking') : mode === 'login' ? t('login.submit') : t('login.recover')}
          </Button>
        </div>
        <div className="mt-4 flex flex-wrap items-center justify-between gap-2 text-small">
          <button
            type="button"
            className="text-accent hover:underline"
            onClick={() => setMode(mode === 'login' ? 'recover' : 'login')}
          >
            {mode === 'login' ? t('login.forgot') : t('login.back')}
          </button>
          <button
            type="button"
            className="text-text-2 hover:text-text"
            onClick={() => close.mutate(undefined)}
          >
            {t('login.close')}
          </button>
        </div>
      </form>
      {isDemo ? (
        <div
          className="mt-4 rounded-md border border-dashed border-border p-4 text-small text-text-2"
          data-testid="demo-accounts"
        >
          <p className="font-medium text-text">{t('login.demoAccounts', { password: DEMO_PASSWORD })}</p>
          <div className="mt-2 flex flex-wrap gap-1.5">
            {DEMO_LOGINS.map((l) => (
              <button
                key={l}
                type="button"
                onClick={() => {
                  setLogin(l);
                  setPassword(DEMO_PASSWORD);
                }}
                className="rounded-sm bg-surface-2 px-2 py-1 font-mono text-caption hover:text-text"
              >
                {l}
              </button>
            ))}
          </div>
        </div>
      ) : null}
    </AuthLayout>
  );
}
