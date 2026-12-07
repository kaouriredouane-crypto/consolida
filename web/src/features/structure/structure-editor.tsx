import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import type { BusinessUnit } from '@/backend/generated/BusinessUnit';
import type { Entity } from '@/backend/generated/Entity';
import { Button } from '@/components/ui/button';
import { Field, Input, Select } from '@/components/ui/field';
import { SidePanel } from '@/components/ui/side-panel';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

export type EditorState =
  { kind: 'entity'; entity?: Entity } | { kind: 'bu'; entityCode: string; bu?: BusinessUnit };

/**
 * Remounts the form for each record opened: its fields are initialised
 * from the record only when the form mounts.
 */
export function editorKey(state: EditorState | null): string {
  if (!state) return 'closed';
  return state.kind === 'entity'
    ? `entity:${state.entity?.code ?? '+'}`
    : `bu:${state.entityCode}:${state.bu?.code ?? '+'}`;
}

const SECTORS = [
  'HIGHER_EDUCATION',
  'HEALTH',
  'SERVICES',
  'INDUSTRY',
  'TRADE',
  'REAL_ESTATE',
  'HOLDING',
  'OTHER',
];
const EMPTY_ENTITY: Entity = {
  code: '',
  name: '',
  sector: 'HIGHER_EDUCATION',
  currency: 'MAD',
  fyStartMonth: 7,
  ownershipBps: 10_000,
  inScopeFrom: null,
  inScopeTo: null,
  active: true,
};

/** Entity and BU forms; validation is done again by the core. */
export function StructureEditor({
  state,
  onClose,
  onSaved,
}: {
  state: EditorState | null;
  onClose: () => void;
  onSaved: (entityCode: string) => void;
}) {
  const { t, tc } = useCodeT();
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  const [entity, setEntity] = useState<Entity>(
    state?.kind === 'entity' ? (state.entity ?? EMPTY_ENTITY) : EMPTY_ENTITY,
  );
  const [bu, setBu] = useState<BusinessUnit>(
    state?.kind === 'bu' && state.bu
      ? state.bu
      : {
          code: '',
          name: '',
          entity: state?.kind === 'bu' ? state.entityCode : '',
          budgetType: 'MIXTE',
          role: 'PRODUCTIVE',
          owner: '',
          active: true,
        },
  );
  const isNew = state?.kind === 'entity' ? !state.entity : state?.kind === 'bu' ? !state.bu : true;

  const save = useMutation({
    mutationFn: () =>
      state?.kind === 'entity'
        ? rpc<Entity>({
            cmd: 'saveEntity',
            args: { ...entity, code: entity.code.trim().toUpperCase() },
          }).then((e) => e.code)
        : rpc<BusinessUnit>({
            cmd: 'saveBusinessUnit',
            args: { ...bu, code: bu.code.trim().toUpperCase() },
          }).then((b) => b.entity),
    onSuccess: (code) => {
      void client.invalidateQueries({ queryKey: ['structure'] });
      push({ text: t('editor.saved', { code }) });
      onSaved(code);
      onClose();
    },
  });

  const title =
    state?.kind === 'bu'
      ? isNew
        ? t('editor.newBu')
        : t('editor.editBu')
      : isNew
        ? t('editor.newEntity')
        : t('editor.editEntity');
  return (
    <SidePanel open={state !== null} onOpenChange={(o) => !o && onClose()} title={title}>
      <form
        className="flex flex-col gap-4"
        data-testid="structure-form"
        onSubmit={(e) => {
          e.preventDefault();
          save.mutate();
        }}
      >
        {state?.kind === 'entity' ? (
          <>
            <div className="grid grid-cols-[120px_1fr] gap-4">
              <Field label={t('structure.fields.code')}>
                {(p) => (
                  <Input
                    id={p.id}
                    value={entity.code}
                    disabled={!isNew}
                    maxLength={20}
                    onChange={(e) => setEntity({ ...entity, code: e.target.value })}
                    data-testid="form-code"
                  />
                )}
              </Field>
              <Field label={t('structure.fields.name')}>
                {(p) => (
                  <Input
                    id={p.id}
                    value={entity.name}
                    maxLength={120}
                    onChange={(e) => setEntity({ ...entity, name: e.target.value })}
                    data-testid="form-name"
                  />
                )}
              </Field>
            </div>
            <div className="grid grid-cols-2 gap-4">
              <Field label={t('structure.fields.sector')}>
                {(p) => (
                  <Select
                    id={p.id}
                    value={entity.sector}
                    onChange={(e) => setEntity({ ...entity, sector: e.target.value })}
                  >
                    {SECTORS.map((s) => (
                      <option key={s} value={s}>
                        {tc(`sectorsList.${s}`)}
                      </option>
                    ))}
                  </Select>
                )}
              </Field>
              <Field label={t('structure.fields.currency')}>
                {(p) => (
                  <Input
                    id={p.id}
                    value={entity.currency}
                    maxLength={3}
                    onChange={(e) => setEntity({ ...entity, currency: e.target.value.toUpperCase() })}
                  />
                )}
              </Field>
              <Field label={t('structure.fields.fyStart')}>
                {(p) => (
                  <Select
                    id={p.id}
                    value={entity.fyStartMonth}
                    onChange={(e) => setEntity({ ...entity, fyStartMonth: Number(e.target.value) })}
                    data-testid="form-fy-start"
                  >
                    {Array.from({ length: 12 }, (_, i) => (
                      <option key={i + 1} value={i + 1}>
                        {tc(`monthsList.${i + 1}`)}
                      </option>
                    ))}
                  </Select>
                )}
              </Field>
              <Field label={`${t('structure.fields.ownership')} (%)`}>
                {(p) => (
                  <Input
                    id={p.id}
                    inputMode="numeric"
                    className="text-end tabular"
                    value={String(Math.round(entity.ownershipBps / 100))}
                    onChange={(e) =>
                      setEntity({
                        ...entity,
                        ownershipBps: Math.round(Number(e.target.value.replace(',', '.')) * 100) || 0,
                      })
                    }
                  />
                )}
              </Field>
              <Field label={t('editor.inScopeFrom')}>
                {(p) => (
                  <Input
                    id={p.id}
                    type="date"
                    value={entity.inScopeFrom ?? ''}
                    onChange={(e) => setEntity({ ...entity, inScopeFrom: e.target.value || null })}
                  />
                )}
              </Field>
              <Field label={t('editor.inScopeTo')}>
                {(p) => (
                  <Input
                    id={p.id}
                    type="date"
                    value={entity.inScopeTo ?? ''}
                    onChange={(e) => setEntity({ ...entity, inScopeTo: e.target.value || null })}
                  />
                )}
              </Field>
            </div>
            <label className="flex items-center gap-2 text-body">
              <input
                type="checkbox"
                className="size-4 accent-[var(--accent)]"
                checked={entity.active}
                onChange={(e) => setEntity({ ...entity, active: e.target.checked })}
              />
              {t('editor.active')}
            </label>
          </>
        ) : (
          <>
            <div className="grid grid-cols-[120px_1fr] gap-4">
              <Field label={t('structure.fields.code')}>
                {(p) => (
                  <Input
                    id={p.id}
                    value={bu.code}
                    disabled={!isNew}
                    maxLength={20}
                    onChange={(e) => setBu({ ...bu, code: e.target.value })}
                    data-testid="form-code"
                  />
                )}
              </Field>
              <Field label={t('structure.fields.name')}>
                {(p) => (
                  <Input
                    id={p.id}
                    value={bu.name}
                    maxLength={120}
                    onChange={(e) => setBu({ ...bu, name: e.target.value })}
                    data-testid="form-name"
                  />
                )}
              </Field>
            </div>
            <div className="grid grid-cols-2 gap-4">
              <Field label={t('structure.fields.type')}>
                {(p) => (
                  <Select
                    id={p.id}
                    value={bu.budgetType}
                    onChange={(e) => setBu({ ...bu, budgetType: e.target.value })}
                  >
                    {['MIXTE', 'CHARGES', 'PRODUITS'].map((v) => (
                      <option key={v} value={v}>
                        {tc(`structure.budgetTypes.${v}`)}
                      </option>
                    ))}
                  </Select>
                )}
              </Field>
              <Field label={t('structure.fields.role')}>
                {(p) => (
                  <Select id={p.id} value={bu.role} onChange={(e) => setBu({ ...bu, role: e.target.value })}>
                    {['PRODUCTIVE', 'SUPPORT'].map((v) => (
                      <option key={v} value={v}>
                        {tc(`structure.roles.${v}`)}
                      </option>
                    ))}
                  </Select>
                )}
              </Field>
            </div>
            <Field label={t('structure.fields.owner')}>
              {(p) => (
                <Input
                  id={p.id}
                  value={bu.owner}
                  maxLength={120}
                  onChange={(e) => setBu({ ...bu, owner: e.target.value })}
                />
              )}
            </Field>
          </>
        )}
        {save.error ? (
          <p role="alert" className="text-small text-negative" data-testid="form-error">
            {errorMessage(t, save.error)}
          </p>
        ) : null}
        <Button type="submit" disabled={save.isPending} data-testid="form-save">
          {t('editor.save')}
        </Button>
      </form>
    </SidePanel>
  );
}
