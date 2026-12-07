import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { KeyRound, Pencil, UserPlus } from 'lucide-react';
import { useState } from 'react';
import type { User } from '@/backend/generated/User';
import { Button } from '@/components/ui/button';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { generatePassword } from '@/features/auth/password-field';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, useProjectStatus, useStructure } from '@/project/use-project';
import { UserPanel, type PanelState } from './user-panel';

/** Users, roles and scopes (EX-P25, PRD §13.1) — administrators only. */
export function UsersPage() {
  const { t, tc } = useCodeT();
  const client = useQueryClient();
  const me = useProjectStatus().data?.session?.login;
  const users = useQuery({ queryKey: ['users'], queryFn: () => rpc<User[]>({ cmd: 'listUsers' }) });
  const structure = useStructure().data;
  const [panel, setPanel] = useState<PanelState | null>(null);
  const push = useToasts((s) => s.push);
  const reset = useMutation({
    mutationFn: (args: { login: string; temporaryPassword: string }) =>
      rpc<User>({ cmd: 'resetPassword', args }),
    onSuccess: (_u, args) => {
      void client.invalidateQueries({ queryKey: ['users'] });
      setPanel({ mode: 'reset', login: args.login, temporaryPassword: args.temporaryPassword });
      push({ text: t('users.resetDone', { login: args.login }) });
    },
  });
  const scopeLabel = (u: User) =>
    u.scope.all ? t('users.allGroup') : [...u.scope.entities, ...u.scope.bus].join(', ') || '—';

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.admin'), t('nav.users')]}
        title={t('users.title')}
        subtitle={t('users.subtitle')}
        actions={
          <Button onClick={() => setPanel({ mode: 'create' })} data-testid="user-add">
            <UserPlus aria-hidden="true" />
            {t('users.add')}
          </Button>
        }
      />
      {users.isError ? <ErrorState onRetry={() => void users.refetch()} /> : null}
      {!users.data && !users.isError ? <Skeleton className="h-72 rounded-md" /> : null}
      {users.data ? (
        <div
          tabIndex={0}
          className="scroll-region overflow-x-auto rounded-md border border-border bg-surface shadow-card"
        >
          <table className="w-full min-w-[760px] text-body" data-testid="users-table">
            <thead>
              <tr className="border-b border-border text-text-3">
                {['login', 'name', 'role', 'scope', 'status'].map((c) => (
                  <th key={c} scope="col" className="caption-label px-5 py-3 text-start">
                    {tc(`users.${c}`)}
                  </th>
                ))}
                <th className="w-24" />
              </tr>
            </thead>
            <tbody>
              {users.data.map((u) => (
                <tr
                  key={u.login}
                  className="h-[var(--row-height)] border-b border-border last:border-0 hover:bg-surface-2"
                >
                  <th scope="row" className="px-5 text-start font-mono text-small font-medium">
                    {u.login}
                    {u.login === me ? (
                      <span className="ms-2 font-sans text-caption text-text-3">({t('users.you')})</span>
                    ) : null}
                  </th>
                  <td className="px-5">{u.displayName}</td>
                  <td className="px-5">
                    <StatusChip tone={u.role === 'GROUP_ADMIN' ? 'accent' : 'neutral'}>
                      {tc(`roles.${u.role}`)}
                    </StatusChip>
                  </td>
                  <td className="max-w-56 truncate px-5 text-text-2">{scopeLabel(u)}</td>
                  <td className="px-5">
                    {!u.active ? (
                      <StatusChip tone="negative">{t('users.inactive')}</StatusChip>
                    ) : u.mustChangePassword ? (
                      <StatusChip tone="warning">{t('users.mustChange')}</StatusChip>
                    ) : (
                      <StatusChip tone="positive">{t('users.active')}</StatusChip>
                    )}
                  </td>
                  <td className="px-3 text-end whitespace-nowrap">
                    <Button
                      variant="ghost"
                      size="icon"
                      aria-label={`${t('users.edit')} ${u.login}`}
                      onClick={() => setPanel({ mode: 'edit', user: u })}
                    >
                      <Pencil aria-hidden="true" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      aria-label={`${t('users.resetPassword')} ${u.login}`}
                      onClick={() => reset.mutate({ login: u.login, temporaryPassword: generatePassword() })}
                    >
                      <KeyRound aria-hidden="true" />
                    </Button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : null}
      <UserPanel
        key={panel ? (panel.mode === 'edit' ? `edit:${panel.user.login}` : panel.mode) : 'closed'}
        state={panel}
        structure={structure}
        onClose={() => setPanel(null)}
      />
    </div>
  );
}
