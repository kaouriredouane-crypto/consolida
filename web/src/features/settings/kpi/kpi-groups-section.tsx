import type { KpiGroup } from '@/backend/generated/KpiGroup';
import { useCodeT } from '@/lib/i18n-helpers';
import type { FieldSpec } from '../record-fields';
import { RecordSection } from '../record-section';
import { useOptions, type SettingsData } from '../settings-data';

/** A group being edited: its members as one line of text. */
type Draft = KpiGroup & { membersText: string };

const split = (text: string): string[] =>
  text
    .split(/[\s,;]+/)
    .map((m) => m.trim())
    .filter(Boolean);

/** Account groups read by the KPI formulas with `GRP("CODE")`. */
export function KpiGroupsSection(data: SettingsData) {
  const { t } = useCodeT();
  const { en } = useOptions(data);
  const fields: FieldSpec<Draft>[] = [
    {
      name: 'code',
      label: t('settings.fields.code'),
      type: 'text',
      maxLength: 30,
      upper: true,
      locked: true,
      mono: true,
      wide: true,
    },
    { name: 'labelFr', label: t('settings.fields.labelFr'), type: 'text', maxLength: 80 },
    { name: 'labelEn', label: t('settings.fields.labelEn'), type: 'text', maxLength: 80 },
    {
      name: 'membersText',
      label: t('settings.kpiGroups.members'),
      type: 'text',
      maxLength: 400,
      mono: true,
      wide: true,
      help: t('settings.kpiGroups.membersHelp'),
    },
  ];
  return (
    <RecordSection<Draft>
      id="kpiGroups"
      kind="KPI_GROUP"
      rows={data.view.settings.kpiGroups.map((g) => ({ ...g, membersText: g.members.join(', ') }))}
      keyOf={(g) => g.code}
      canEdit={data.canEdit}
      fields={fields}
      blank={() => ({ code: '', labelFr: '', labelEn: '', members: [], membersText: '' })}
      prepare={({ membersText, ...g }) => ({ ...g, members: split(membersText) }) as Draft}
      columns={[
        { key: 'code', header: t('settings.fields.code'), cell: (g) => g.code, className: 'font-mono' },
        { key: 'label', header: t('settings.fields.label'), cell: (g) => (en ? g.labelEn : g.labelFr) },
        {
          key: 'members',
          header: t('settings.kpiGroups.members'),
          cell: (g) => g.membersText,
          className: 'font-mono text-small text-text-2',
        },
      ]}
    />
  );
}
