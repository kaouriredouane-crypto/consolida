import type { IcRule } from '@/backend/generated/IcRule';
import { useCodeT } from '@/lib/i18n-helpers';
import type { FieldSpec } from './record-fields';
import { RecordSection } from './record-section';
import { useOptions, type SettingsData } from './settings-data';

/** Intragroup flow rules used by eliminations (EX-C10). */
export function IntercompanySection(data: SettingsData) {
  const { t } = useCodeT();
  const { accounts, entities } = useOptions(data);
  const label = (list: { value: string; label: string }[], v: string) =>
    list.find((o) => o.value === v)?.label ?? v;
  const fields: FieldSpec<IcRule>[] = [
    { name: 'entity', label: t('common.entity'), type: 'select', options: entities, locked: true },
    { name: 'account', label: t('settings.fields.account'), type: 'select', options: accounts, locked: true },
    {
      name: 'partner',
      label: t('settings.fields.partner'),
      type: 'select',
      options: entities,
      optional: true,
      emptyLabel: t('settings.intercompany.fromColumn'),
      wide: true,
      help: t('settings.intercompany.partnerHelp'),
    },
  ];
  return (
    <RecordSection<IcRule>
      id="intercompany"
      kind="IC_RULE"
      rows={data.view.settings.icRules}
      keyOf={(r) => `${r.entity}:${r.account}`}
      canEdit={data.canEdit}
      fields={fields}
      blank={() => ({ entity: entities[0]?.value ?? '', account: accounts[0]?.value ?? '', partner: null })}
      columns={[
        { key: 'entity', header: t('common.entity'), cell: (r) => label(entities, r.entity) },
        { key: 'account', header: t('settings.fields.account'), cell: (r) => label(accounts, r.account) },
        {
          key: 'partner',
          header: t('settings.fields.partner'),
          cell: (r) => (r.partner ? label(entities, r.partner) : t('settings.intercompany.fromColumn')),
          className: 'text-text-2',
        },
      ]}
    />
  );
}
