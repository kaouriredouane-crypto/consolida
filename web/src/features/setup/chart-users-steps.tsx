import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Check, Copy, UserPlus } from 'lucide-react';
import { useState } from 'react';
import type { ChartTemplate } from '@/backend/generated/ChartTemplate';
import type { ImportReport } from '@/backend/generated/ImportReport';
import type { Role } from '@/backend/generated/Role';
import type { Scope } from '@/backend/generated/Scope';
import type { StructureView } from '@/backend/generated/StructureView';
import type { User } from '@/backend/generated/User';
import { Button } from '@/components/ui/button';
import { Field, Input, Select } from '@/components/ui/field';
import { ROLES, ScopePicker } from '@/features/admin/user-panel';
import { generatePassword } from '@/features/auth/password-field';
import { SETTINGS_KEY } from '@/features/settings/use-settings';
import { cn } from '@/lib/cn';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

const TEMPLATES: ChartTemplate[] = ['CGNC_SIMPLIFIED', 'HIGHER_EDUCATION', 'CLINIC', 'GENERIC_INTERNATIONAL'];

/** Proposed template: the sector of the first entity, else the CGNC. */
export function proposedTemplate(structure: StructureView): ChartTemplate {
  const sector = structure.entities[0]?.entity.sector;
  return sector === 'HIGHER_EDUCATION'
    ? 'HIGHER_EDUCATION'
    : sector === 'HEALTH'
      ? 'CLINIC'
      : 'CGNC_SIMPLIFIED';
}

export function ChartStep({ structure, accounts }: { structure: StructureView; accounts: number }) {
  const { t, tc } = useCodeT();
  const client = useQueryClient();
  const [template, setTemplate] = useState<ChartTemplate>(proposedTemplate(structure));
  const apply = useMutation({
    mutationFn: () => rpc<ImportReport>({ cmd: 'applyChartTemplate', args: { template } }),
    onSuccess: () => void client.invalidateQueries({ queryKey: SETTINGS_KEY }),
  });
  return (
    <div className="flex flex-col gap-4">
      <div
        role="radiogroup"
        aria-label={t('setup.steps.chart')}
        className="grid grid-cols-1 gap-2 sm:grid-cols-2"
      >
        {TEMPLATES.map((v) => (
          <button
            key={v}
            type="button"
            role="radio"
            aria-checked={template === v}
            onClick={() => setTemplate(v)}
            className={cn(
              'flex flex-col items-start gap-1 rounded-md border p-4 text-start transition-colors',
              template === v ? 'border-accent bg-accent-soft' : 'border-border hover:bg-surface-2',
            )}
            data-testid={`setup-template-${v}`}
          >
            <span className="text-body font-medium">{tc(`settings.chartTemplates.${v}`)}</span>
            <span className="text-caption text-text-2">
              {v === proposedTemplate(structure) ? t('setup.proposed') : tc(`setup.templateHint.${v}`)}
            </span>
          </button>
        ))}
      </div>
      <Button
        className="self-start"
        disabled={apply.isPending}
        onClick={() => apply.mutate()}
        data-testid="setup-template-apply"
      >
        {t('settings.accounts.template')}
      </Button>
      {apply.data ? (
        <p className="flex items-center gap-2 text-small text-positive-text" role="status">
          <Check className="size-4" aria-hidden="true" />
          {t('settings.templateDone', { imported: apply.data.imported, skipped: apply.data.skipped })}
        </p>
      ) : null}
      {apply.error ? (
        <p role="alert" className="text-small text-negative">
          {errorMessage(t, apply.error)}
        </p>
      ) : null}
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
