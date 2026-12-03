import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Copy, UserPlus } from 'lucide-react';
import { useState } from 'react';
import type { Role } from '@/backend/generated/Role';
import type { Scope } from '@/backend/generated/Scope';
import type { StructureView } from '@/backend/generated/StructureView';
import type { User } from '@/backend/generated/User';
import { Button } from '@/components/ui/button';
import { Field, Input, Select } from '@/components/ui/field';
import { ROLES, ScopePicker } from '@/features/admin/user-panel';
import { generatePassword } from '@/features/auth/password-field';
import { ChartTemplates } from '@/features/settings/chart-templates';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

export function ChartStep({ structure, accounts }: { structure: StructureView; accounts: number }) {
  const { t } = useCodeT();
  return (
    <div className="flex flex-col gap-4">
      <ChartTemplates structure={structure} testId="setup-templates" />
      <p className="text-small text-text-2">{t('setup.chartCount', { count: accounts })}</p>
    </div>
  );
}

export function UsersStep({ structure }: { structure: StructureView }) {
  const { t, tc } = useCodeT();
  const client = useQueryClient();
  const users = useQuery({ queryKey: ['users'], queryFn: () => rpc<User[]>({ cmd: 'listUsers' }) });
  const [login, setLogin] = useState('');
  const [name, setName] = useState('');
  const [role, setRole] = useState<Role>('GROUP_CONTROLLER');
  const [scope, setScope] = useState<Scope>({ all: true, entities: [], bus: [] });
  const [created, setCreated] = useState<{ login: string; password: string } | null>(null);
  const create = useMutation({
    mutationFn: (temporaryPassword: string) =>
      rpc<User>({ cmd: 'createUser', args: { login, displayName: name, role, scope, temporaryPassword } }),
    onSuccess: (u, password) => {
      void client.invalidateQueries({ queryKey: ['users'] });
      setCreated({ login: u.login, password });
      setLogin('');
      setName('');
    },
  });
  return (
    <div className="flex flex-col gap-4">
      <form
        className="grid grid-cols-1 gap-3 sm:grid-cols-3"
        onSubmit={(e) => {
          e.preventDefault();
          create.mutate(generatePassword());
        }}
      >
        <Field label={t('users.login')}>
          {(p) => (
            <Input
              id={p.id}
              value={login}
              maxLength={32}
              onChange={(e) => setLogin(e.target.value)}
              data-testid="setup-user-login"
            />
          )}
        </Field>
        <Field label={t('users.name')}>
          {(p) => (
            <Input
              id={p.id}
              value={name}
              maxLength={120}
              onChange={(e) => setName(e.target.value)}
              data-testid="setup-user-name"
            />
          )}
        </Field>
        <Field label={t('users.role')}>
          {(p) => (
            <Select
              id={p.id}
              value={role}
              onChange={(e) => setRole(e.target.value as Role)}
              data-testid="setup-user-role"
            >
              {ROLES.map((r) => (
                <option key={r} value={r}>
                  {tc(`roles.${r}`)}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <div className="sm:col-span-3">
          <ScopePicker scope={scope} onChange={setScope} structure={structure} />
        </div>
        <Button
          type="submit"
          className="self-start sm:col-span-3 sm:justify-self-start"
          disabled={create.isPending}
          data-testid="setup-user-add"
        >
          <UserPlus aria-hidden="true" />
          {t('users.add')}
        </Button>
      </form>
      {create.error ? (
        <p role="alert" className="text-small text-negative">
          {errorMessage(t, create.error)}
        </p>
      ) : null}
      {created ? (
        <div
          className="flex flex-wrap items-center gap-3 rounded-sm bg-surface-2 px-4 py-3 text-small"
          data-testid="setup-user-created"
        >
          <span>{t('setup.tempPassword', { login: created.login })}</span>
          <code className="font-mono font-medium">{created.password}</code>
          <Button
            variant="ghost"
            size="sm"
            onClick={() => void navigator.clipboard?.writeText(created.password)}
          >
            <Copy aria-hidden="true" />
            {t('setup.copy')}
          </Button>
        </div>
      ) : null}
      <p className="text-small text-text-2">{t('setup.usersCount', { count: users.data?.length ?? 0 })}</p>
    </div>
  );
}
