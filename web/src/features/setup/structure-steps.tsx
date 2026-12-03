import { useMutation, useQueryClient } from '@tanstack/react-query';
import { Plus } from 'lucide-react';
import { useState } from 'react';
import type { BusinessUnit } from '@/backend/generated/BusinessUnit';
import type { Entity } from '@/backend/generated/Entity';
import type { StructureView } from '@/backend/generated/StructureView';
import { Button } from '@/components/ui/button';
import { Field, Input, Select } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { SECTORS } from '@/features/settings/settings-data';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

/** List of what already exists, shown under each quick-add form. */
function Existing({ items, empty }: { items: string[]; empty: string }) {
  return items.length ? (
    <ul className="flex flex-wrap gap-2" data-testid="setup-existing">
      {items.map((i) => (
        <li key={i} className="rounded-sm bg-surface-2 px-2.5 py-1 text-small">
          {i}
        </li>
      ))}
    </ul>
  ) : (
    <p className="text-small text-text-3">{empty}</p>
  );
}

function useStructureSave<T>(run: (args: T) => Promise<unknown>, onDone: () => void) {
  const { t } = useCodeT();
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  return useMutation({
    mutationFn: run,
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ['structure'] });
      push({ text: t('setup.added') });
      onDone();
    },
  });
}

export function EntitiesStep({ structure, currency }: { structure: StructureView; currency: string }) {
  const { t, tc } = useCodeT();
  const [code, setCode] = useState('');
  const [name, setName] = useState('');
  const [sector, setSector] = useState<string>('HIGHER_EDUCATION');
  // The owner's group closes its fiscal year in June (exercise from July).
  const [fyStart, setFyStart] = useState(7);
  const save = useStructureSave(
    (args: Entity) => rpc<Entity>({ cmd: 'saveEntity', args }),
    () => {
      setCode('');
      setName('');
    },
  );
  return (
    <div className="flex flex-col gap-5">
      <form
        className="grid grid-cols-1 items-end gap-3 sm:grid-cols-[110px_1fr_180px_140px_auto]"
        onSubmit={(e) => {
          e.preventDefault();
          save.mutate({
            code: code.trim().toUpperCase(),
            name,
            sector,
            currency,
            fyStartMonth: fyStart,
            ownershipBps: 10_000,
            inScopeFrom: null,
            inScopeTo: null,
            active: true,
          });
        }}
      >
        <Field label={t('settings.fields.code')}>
          {(p) => (
            <Input
              id={p.id}
              value={code}
              maxLength={20}
              onChange={(e) => setCode(e.target.value)}
              data-testid="setup-entity-code"
            />
          )}
        </Field>
        <Field label={t('settings.fields.name')}>
          {(p) => (
            <Input
              id={p.id}
              value={name}
              maxLength={120}
              onChange={(e) => setName(e.target.value)}
              data-testid="setup-entity-name"
            />
          )}
        </Field>
        <Field label={t('settings.fields.sector')}>
          {(p) => (
            <Select
              id={p.id}
              value={sector}
              onChange={(e) => setSector(e.target.value)}
              data-testid="setup-entity-sector"
            >
              {SECTORS.map((s) => (
                <option key={s} value={s}>
                  {tc(`sectorsList.${s}`)}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('structure.fields.fyStart')}>
          {(p) => (
            <Select
              id={p.id}
              value={fyStart}
              onChange={(e) => setFyStart(Number(e.target.value))}
              data-testid="setup-entity-fy-start"
            >
              {Array.from({ length: 12 }, (_, i) => (
                <option key={i + 1} value={i + 1}>
                  {tc(`monthsList.${i + 1}`)}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Button type="submit" disabled={save.isPending} data-testid="setup-entity-add">
          <Plus aria-hidden="true" />
          {t('setup.add')}
        </Button>
      </form>
      {save.error ? (
        <p role="alert" className="text-small text-negative">
          {errorMessage(t, save.error)}
        </p>
      ) : null}
      <p className="text-small text-text-2">{t('setup.entitiesHint')}</p>
      <Existing
        items={structure.entities.map((n) => `${n.entity.code} · ${n.entity.name}`)}
        empty={t('setup.none')}
      />
    </div>
  );
}

export function BusStep({ structure }: { structure: StructureView }) {
  const { t, tc } = useCodeT();
  const [entity, setEntity] = useState(structure.entities[0]?.entity.code ?? '');
  const [code, setCode] = useState('');
  const [name, setName] = useState('');
  const [role, setRole] = useState('PRODUCTIVE');
  const save = useStructureSave(
    (args: BusinessUnit) => rpc<BusinessUnit>({ cmd: 'saveBusinessUnit', args }),
    () => {
      setCode('');
      setName('');
    },
  );
  if (!structure.entities.length) return <p className="text-small text-text-2">{t('setup.busNeedEntity')}</p>;
  return (
    <div className="flex flex-col gap-5">
      <form
        className="grid grid-cols-1 items-end gap-3 sm:grid-cols-2"
        onSubmit={(e) => {
          e.preventDefault();
          save.mutate({
            code: code.trim().toUpperCase(),
            name,
            entity,
            budgetType: role === 'SUPPORT' ? 'CHARGES' : 'MIXTE',
            role,
            owner: '',
            active: true,
          });
        }}
      >
        <Field label={t('common.entity')}>
          {(p) => (
            <Select
              id={p.id}
              value={entity}
              onChange={(e) => setEntity(e.target.value)}
              data-testid="setup-bu-entity"
            >
              {structure.entities.map((n) => (
                <option key={n.entity.code} value={n.entity.code}>
                  {n.entity.code} · {n.entity.name}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('structure.fields.role')}>
          {(p) => (
            <Select id={p.id} value={role} onChange={(e) => setRole(e.target.value)}>
              {['PRODUCTIVE', 'SUPPORT'].map((r) => (
                <option key={r} value={r}>
                  {tc(`structure.roles.${r}`)}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('settings.fields.code')}>
          {(p) => (
            <Input
              id={p.id}
              value={code}
              maxLength={20}
              onChange={(e) => setCode(e.target.value)}
              data-testid="setup-bu-code"
            />
          )}
        </Field>
        <Field label={t('settings.fields.name')}>
          {(p) => (
            <Input
              id={p.id}
              value={name}
              maxLength={120}
              onChange={(e) => setName(e.target.value)}
              data-testid="setup-bu-name"
            />
          )}
        </Field>
        <Button
          type="submit"
          className="self-start sm:col-span-2 sm:justify-self-start"
          disabled={save.isPending}
          data-testid="setup-bu-add"
        >
          <Plus aria-hidden="true" />
          {t('setup.add')}
        </Button>
      </form>
      {save.error ? (
        <p role="alert" className="text-small text-negative">
          {errorMessage(t, save.error)}
        </p>
      ) : null}
      <Existing
        items={structure.entities.flatMap((n) =>
          n.bus.map((b) => `${b.code} · ${b.name} (${n.entity.code})`),
        )}
        empty={t('setup.none')}
      />
    </div>
  );
}
