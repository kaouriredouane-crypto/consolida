import { Loader2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import type { ProjectStatus } from '@/backend';
import { Button } from '@/components/ui/button';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, useStatusMutation } from '@/project/use-project';
import { AuthLayout } from './auth-layout';
import { PasswordField } from './password-field';

/** Temporary password must be replaced before anything else. */
export function ChangePasswordScreen() {
  const { t } = useCodeT();
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  const [confirm, setConfirm] = useState('');
  const change = useStatusMutation(() =>
    rpc<ProjectStatus>({ cmd: 'changePassword', args: { current, newPassword: next } }),
  );
  const submit = (e: FormEvent) => {
    e.preventDefault();
    change.mutate(undefined);
  };
  return (
    <AuthLayout>
      <form
        onSubmit={submit}
        className="rounded-lg border border-border bg-surface p-6 shadow-card"
        data-testid="change-password"
      >
        <h1 className="text-h2 font-semibold">{t('login.mustChangeTitle')}</h1>
        <p className="mt-1 text-small text-text-2">{t('login.mustChangeBody')}</p>
        <div className="mt-5 flex flex-col gap-4">
          <PasswordField
            label={t('login.current')}
            value={current}
            onChange={setCurrent}
            autoComplete="current-password"
            testId="current-password"
          />
          <PasswordField
            label={t('login.newPassword')}
            value={next}
            onChange={setNext}
            autoComplete="new-password"
            gauge
            testId="new-password"
          />
          <PasswordField
            label={t('create.confirm')}
            value={confirm}
            onChange={setConfirm}
            autoComplete="new-password"
            testId="confirm-password"
            error={confirm && confirm !== next ? t('create.mismatch') : undefined}
          />
          {change.error ? (
            <p role="alert" className="text-small text-negative">
              {errorMessage(t, change.error)}
            </p>
          ) : null}
          <Button
            type="submit"
            className="h-10"
            disabled={change.isPending || !current || next.length < 12 || next !== confirm}
            data-testid="change-submit"
          >
            {change.isPending ? <Loader2 className="animate-spin" aria-hidden="true" /> : null}
            {t('login.change')}
          </Button>
        </div>
      </form>
    </AuthLayout>
  );
}
