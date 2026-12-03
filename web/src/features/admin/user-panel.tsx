import { useMutation, useQueryClient } from '@tanstack/react-query';
import { RefreshCw } from 'lucide-react';
import { useState } from 'react';
import type { Role } from '@/backend/generated/Role';
import type { Scope } from '@/backend/generated/Scope';
import type { StructureView } from '@/backend/generated/StructureView';
import type { User } from '@/backend/generated/User';
import { Button } from '@/components/ui/button';
import { Field, Input, Select } from '@/components/ui/field';
import { SidePanel } from '@/components/ui/side-panel';
import { useToasts } from '@/components/ui/toast';
import { generatePassword } from '@/features/auth/password-field';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

export type PanelState =
  | { mode: 'create' }
  | { mode: 'edit'; user: User }
  | { mode: 'reset'; login: string; temporaryPassword: string };

export const ROLES: Role[] = ['GROUP_ADMIN', 'GROUP_CONTROLLER', 'ENTITY_CONTROLLER', 'DIRECTION', 'AUDITOR'];

export function ScopePicker({
  scope,
  onChange,
  structure,
}: {
  scope: Scope;
  onChange: (s: Scope) => void;
  structure: StructureView | undefined;
}) {
  const { t } = useCodeT();
  const toggle = (list: string[], code: string) =>
    list.includes(code) ? list.filter((c) => c !== code) : [...list, code];
  return (
    <fieldset className="rounded-md border border-border p-3">
      <legend className="px-1 text-small font-medium">{t('users.scope')}</legend>
      <label className="flex items-center gap-2 text-body">
        <input
          type="checkbox"
          className="size-4 accent-[var(--accent)]"
          checked={scope.all}
          onChange={(e) => onChange({ ...scope, all: e.target.checked })}
        />
        {t('users.scopeAll')}
      </label>
      {!scope.all ? (
        <div className="mt-3 flex max-h-64 flex-col gap-2 overflow-y-auto" data-testid="scope-picker">
          <p className="text-caption text-text-3">{t('users.scopeHint')}</p>
          {structure?.entities.map((n) => (
            <div key={n.entity.code}>
              <label className="flex items-center gap-2 text-body font-medium">
                <input
                  type="checkbox"
                  className="size-4 accent-[var(--accent)]"
                  checked={scope.entities.includes(n.entity.code)}
                  onChange={() => onChange({ ...scope, entities: toggle(scope.entities, n.entity.code) })}
                />
                {n.entity.name} <span className="text-caption text-text-3">{n.entity.code}</span>
              </label>
              <div className="ms-6 mt-1 flex flex-wrap gap-x-4 gap-y-1">
                {n.bus.map((b) => (
                  <label key={b.code} className="flex items-center gap-1.5 text-small text-text-2">
                    <input
                      type="checkbox"
                      className="size-3.5 accent-[var(--accent)]"
                      disabled={scope.entities.includes(n.entity.code)}
                      checked={scope.entities.includes(n.entity.code) || scope.bus.includes(b.code)}
                      onChange={() => onChange({ ...scope, bus: toggle(scope.bus, b.code) })}
                    />
                    {b.name}
                  </label>
                ))}
              </div>
            </div>
          ))}
        </div>
      ) : null}
    </fieldset>
  );
}

/** Create or edit a user, or show a new temporary password. */
export function UserPanel({
  state,
  structure,
  onClose,
}: {
  state: PanelState | null;
  structure: StructureView | undefined;
  onClose: () => void;
}) {
  const { t, tc } = useCodeT();
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  const editing = state?.mode === 'edit' ? state.user : null;
  const [login, setLogin] = useState(editing?.login ?? '');
  const [name, setName] = useState(editing?.displayName ?? '');
  const [role, setRole] = useState<Role>(editing?.role ?? 'ENTITY_CONTROLLER');
  const [scope, setScope] = useState<Scope>(editing?.scope ?? { all: false, entities: [], bus: [] });
  const [active, setActive] = useState(editing?.active ?? true);
  const [temporary, setTemporary] = useState(generatePassword);

  const save = useMutation({
    mutationFn: () =>
      editing
        ? rpc<User>({ cmd: 'updateUser', args: { login, displayName: name, role, scope, active } })
        : rpc<User>({
            cmd: 'createUser',
            args: { login, displayName: name, role, scope, temporaryPassword: temporary },
          }),
    onSuccess: (u) => {
      void client.invalidateQueries({ queryKey: ['users'] });
      push({ text: editing ? t('users.saved') : t('users.created', { login: u.login }) });
      onClose();
    },
  });

  const title =
    state?.mode === 'edit'
      ? t('users.edit')
      : state?.mode === 'reset'
        ? t('users.resetPassword')
        : t('users.add');
  return (
    <SidePanel open={state !== null} onOpenChange={(o) => !o && onClose()} title={title}>
      {state?.mode === 'reset' ? (
        <div className="flex flex-col gap-3" data-testid="temporary-password">
          <p className="text-body">{t('users.temporaryHint')}</p>
          <p className="rounded-md bg-surface-2 p-4 text-center font-mono text-h3 font-semibold tracking-wide">
            {state.temporaryPassword}
          </p>
        </div>
      ) : state ? (
        <form
          className="flex flex-col gap-4"
          onSubmit={(e) => {
            e.preventDefault();
            save.mutate();
          }}
          data-testid="user-form"
        >
          <Field label={t('users.login')}>
            {(p) => (
              <Input
                id={p.id}
                value={login}
                disabled={Boolean(editing)}
                onChange={(e) => setLogin(e.target.value)}
                data-testid="user-login"
              />
            )}
          </Field>
          <Field label={t('users.name')}>
            {(p) => (
              <Input
                id={p.id}
                value={name}
                onChange={(e) => setName(e.target.value)}
                data-testid="user-name"
              />
            )}
          </Field>
          <Field label={t('users.role')}>
            {(p) => (
              <Select
                id={p.id}
                value={role}
                onChange={(e) => setRole(e.target.value as Role)}
                data-testid="user-role"
              >
                {ROLES.map((r) => (
                  <option key={r} value={r}>
                    {tc(`roles.${r}`)}
                  </option>
                ))}
              </Select>
            )}
          </Field>
          <ScopePicker scope={scope} onChange={setScope} structure={structure} />
          {editing ? (
            <label className="flex items-center gap-2 text-body">
              <input
                type="checkbox"
                className="size-4 accent-[var(--accent)]"
                checked={active}
                onChange={(e) => setActive(e.target.checked)}
              />
              {t('users.accountActive')}
            </label>
          ) : (
            <Field label={t('users.temporary')} help={t('users.temporaryHint')}>
              {(p) => (
                <div className="flex gap-2">
                  <Input
                    id={p.id}
                    aria-describedby={p.describedBy}
                    className="font-mono"
                    value={temporary}
                    onChange={(e) => setTemporary(e.target.value)}
                  />
                  <Button
                    variant="secondary"
                    size="icon"
                    aria-label={t('password.generate')}
                    onClick={() => setTemporary(generatePassword())}
                  >
                    <RefreshCw aria-hidden="true" />
                  </Button>
                </div>
              )}
            </Field>
          )}
          {save.error ? (
            <p role="alert" className="text-small text-negative">
              {errorMessage(t, save.error)}
            </p>
          ) : null}
          <Button type="submit" disabled={save.isPending || !login || !name} data-testid="user-save">
            {t('users.save')}
          </Button>
        </form>
      ) : null}
    </SidePanel>
  );
}
