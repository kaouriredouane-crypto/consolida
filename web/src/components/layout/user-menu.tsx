import * as Dialog from '@radix-ui/react-dialog';
import { KeyRound, Lock, LogOut } from 'lucide-react';
import { useState } from 'react';
import type { ProjectStatus } from '@/backend';
import { Button } from '@/components/ui/button';
import { PasswordField } from '@/features/auth/password-field';
import { useSessionMemo } from '@/features/auth/session-memo';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, useProjectStatus, useStatusMutation } from '@/project/use-project';
import { useToasts } from '@/components/ui/toast';
import { StylePicker } from './style-picker';

function initials(name: string) {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase())
    .join('');
}

/** Avatar menu: identity, password change, lock, close (EX-SEC03). */
export function UserMenu() {
  const { t, tc } = useCodeT();
  const session = useProjectStatus().data?.session;
  const [open, setOpen] = useState(false);
  const [changing, setChanging] = useState(false);
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  const push = useToasts((s) => s.push);
  const setLastLogin = useSessionMemo((s) => s.setLastLogin);
  const lock = useStatusMutation(() => rpc<ProjectStatus>({ cmd: 'lock' }));
  const close = useStatusMutation(() => rpc<ProjectStatus>({ cmd: 'close' }));
  const change = useStatusMutation(() =>
    rpc<ProjectStatus>({ cmd: 'changePassword', args: { current, newPassword: next } }),
  );
  if (!session) return null;
  const item =
    'flex h-9 w-full items-center gap-2.5 rounded-sm px-2.5 text-start text-body hover:bg-surface-2 [&_svg]:size-4 [&_svg]:text-text-3';
  return (
    <Dialog.Root open={open} onOpenChange={setOpen}>
      <Dialog.Trigger asChild>
        <button
          type="button"
          aria-label={`${initials(session.displayName)} · ${t('shell.userMenu')}`}
          data-testid="user-menu"
          className="grid size-8 place-items-center rounded-full bg-accent-soft text-caption font-semibold text-accent hover:ring-2 hover:ring-focus"
        >
          {initials(session.displayName)}
        </button>
      </Dialog.Trigger>
      <Dialog.Portal>
        <Dialog.Content className="fixed end-4 top-14 z-50 w-72 rounded-md border border-border bg-surface p-2 shadow-float outline-none">
          <Dialog.Title className="px-2.5 pt-1.5 text-body font-semibold">{session.displayName}</Dialog.Title>
          <Dialog.Description className="px-2.5 pb-2 text-caption text-text-3">
            {session.login} · {tc(`roles.${session.role}`)}
          </Dialog.Description>
          <div className="border-t border-border">
            <StylePicker />
          </div>
          <div className="border-t border-border pt-1.5">
            {changing ? (
              <form
                className="flex flex-col gap-3 p-2"
                onSubmit={(e) => {
                  e.preventDefault();
                  change.mutate(undefined, {
                    onSuccess: () => {
                      setChanging(false);
                      setCurrent('');
                      setNext('');
                      push({ text: t('users.saved') });
                    },
                  });
                }}
              >
                <PasswordField
                  label={t('login.current')}
                  value={current}
                  onChange={setCurrent}
                  autoComplete="current-password"
                />
                <PasswordField
                  label={t('login.newPassword')}
                  value={next}
                  onChange={setNext}
                  autoComplete="new-password"
                  gauge
                />
                {change.error ? (
                  <p className="text-caption text-negative">{errorMessage(t, change.error)}</p>
                ) : null}
                <Button type="submit" size="sm" disabled={!current || next.length < 12 || change.isPending}>
                  {t('login.change')}
                </Button>
              </form>
            ) : (
              <button type="button" className={item} onClick={() => setChanging(true)}>
                <KeyRound aria-hidden="true" />
                {t('shell.changePassword')}
              </button>
            )}
            <button
              type="button"
              className={item}
              data-testid="menu-lock"
              onClick={() => {
                setLastLogin(session.login);
                lock.mutate(undefined);
              }}
            >
              <Lock aria-hidden="true" />
              {t('shell.lock')}
            </button>
            <button
              type="button"
              className={item}
              data-testid="menu-close"
              onClick={() => close.mutate(undefined)}
            >
              <LogOut aria-hidden="true" />
              {t('shell.closeProject')}
            </button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
