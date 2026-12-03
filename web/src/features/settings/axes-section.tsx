import { Plus, X } from 'lucide-react';
import type { Axis } from '@/backend/generated/Axis';
import type { EntityGroup } from '@/backend/generated/EntityGroup';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { AxesMatrix } from './axes-matrix';
import { RecordFields, type FieldSpec } from './record-fields';
import { RecordSection } from './record-section';
import { useOptions, type SettingsData } from './settings-data';

/** Values of an axis: code and label, added or removed in place. */
function ValuesEditor({ draft, setDraft }: { draft: Axis; setDraft: (next: Axis) => void }) {
  const { t } = useCodeT();
  const update = (i: number, field: 'code' | 'label', v: string) =>
    setDraft({
      ...draft,
      values: draft.values.map((x, j) =>
        j === i ? { ...x, [field]: field === 'code' ? v.toUpperCase() : v } : x,
      ),
    });
  return (
    <fieldset className="flex flex-col gap-2" data-testid="axis-values">
      <legend className="mb-1 text-small font-medium">{t('settings.axes.values')}</legend>
      <p className="text-caption text-text-2">{t('settings.axes.valuesHelp')}</p>
      {draft.values.length ? (
        <div
          className="grid grid-cols-[110px_1fr_auto] gap-2 text-caption font-medium text-text-2"
          aria-hidden="true"
        >
          <span>{t('settings.fields.code')}</span>
          <span>{t('settings.fields.label')}</span>
          <span className="w-9" />
        </div>
      ) : null}
      {draft.values.map((v, i) => (
        <div key={i} className="grid grid-cols-[110px_1fr_auto] gap-2">
          <Input
            aria-label={`${t('settings.fields.code')} ${i + 1}`}
            className="font-mono"
            maxLength={20}
            placeholder={t('settings.axes.codeExample')}
            value={v.code}
            onChange={(e) => update(i, 'code', e.target.value)}
          />
          <Input
            aria-label={`${t('settings.fields.label')} ${i + 1}`}
            maxLength={120}
            placeholder={t('settings.axes.labelExample')}
            value={v.label}
            onChange={(e) => update(i, 'label', e.target.value)}
          />
          <Button
            variant="ghost"
            size="icon"
            aria-label={`${t('settings.delete')} ${v.code}`}
            onClick={() => {
              const assignments = Object.fromEntries(
                Object.entries(draft.assignments).filter(([, value]) => value !== v.code),
              );
              setDraft({ ...draft, values: draft.values.filter((_, j) => j !== i), assignments });
            }}
          >
            <X aria-hidden="true" />
          </Button>
        </div>
      ))}
      <Button
        variant="ghost"
        size="sm"
        className="self-start"
        onClick={() => setDraft({ ...draft, values: [...draft.values, { code: '', label: '' }] })}
        data-testid="axis-value-add"
      >
        <Plus aria-hidden="true" />
        {t('settings.axes.addValue')}
      </Button>
    </fieldset>
  );
}

/** Transverse axes, BU matrix and entity groups (EX-P04, EX-P05). */
export function AxesSection(data: SettingsData) {
  const { t } = useCodeT();
  const { entities } = useOptions(data);
  const { axes, groups } = data.view.settings;
  const axisFields: FieldSpec<Axis>[] = [
    {
      name: 'code',
      label: t('settings.fields.code'),
      type: 'text',
      maxLength: 20,
      upper: true,
      locked: true,
      mono: true,
    },
    { name: 'name', label: t('settings.fields.name'), type: 'text' },
  ];
  const groupFields: FieldSpec<EntityGroup>[] = [
    {
      name: 'code',
      label: t('settings.fields.code'),
      type: 'text',
      maxLength: 20,
      upper: true,
      locked: true,
      mono: true,
    },
    { name: 'name', label: t('settings.fields.name'), type: 'text' },
    { name: 'members', label: t('settings.groups.members'), type: 'multi', options: entities },
  ];
  return (
    <div className="flex flex-col gap-8">
      <RecordSection<Axis>
        id="axes"
        kind="AXIS"
        rows={axes}
        keyOf={(a) => a.code}
        canEdit={data.canEdit}
        blank={() => ({ code: '', name: '', values: [{ code: '', label: '' }], assignments: {} })}
        renderForm={(draft, setDraft, isNew, setValidity) => (
          <>
            <RecordFields
              fields={axisFields}
              value={draft}
              isNew={isNew}
              onChange={setDraft}
              onValidity={setValidity}
            />
            <ValuesEditor draft={draft} setDraft={setDraft} />
          </>
        )}
        columns={[
          {
            key: 'name',
            header: t('settings.fields.name'),
            cell: (a) => (
              <>
                {a.name} <span className="text-caption font-normal text-text-3">{a.code}</span>
              </>
            ),
          },
          {
            key: 'values',
            header: t('settings.axes.values'),
            cell: (a) => a.values.map((v) => v.label).join(' · '),
            className: 'text-text-2',
          },
          {
            key: 'assigned',
            header: t('settings.axes.assigned'),
            cell: (a) => Object.keys(a.assignments).length,
            align: 'end',
          },
        ]}
      />
      {axes.length ? (
        <AxesMatrix
          key={JSON.stringify(axes)}
          axes={axes}
          structure={data.structure}
          canEdit={data.canEdit}
        />
      ) : null}
      <RecordSection<EntityGroup>
        id="groups"
        kind="GROUP"
        rows={groups}
        keyOf={(g) => g.code}
        canEdit={data.canEdit}
        fields={groupFields}
        blank={() => ({ code: '', name: '', members: [] })}
        columns={[
          {
            key: 'name',
            header: t('settings.fields.name'),
            cell: (g) => (
              <>
                {g.name} <span className="text-caption font-normal text-text-3">{g.code}</span>
              </>
            ),
          },
          {
            key: 'members',
            header: t('settings.groups.members'),
            cell: (g) => g.members.join(', '),
            className: 'text-text-2',
          },
        ]}
      />
    </div>
  );
}
