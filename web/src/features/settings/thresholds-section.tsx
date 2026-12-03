import type { Threshold } from '@/backend/generated/Threshold';
import { formatBps, formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import type { FieldSpec } from './record-fields';
import { RecordSection } from './record-section';
import { useOptions, type SettingsData } from './settings-data';

const SCOPE_ORDER: Record<string, number> = { DEFAULT: 0, ENTITY: 1, ACCOUNT: 2 };
const key = (s: Threshold) => (s.scope === 'DEFAULT' ? 'DEFAULT' : `${s.scope}:${s.target}`);

/**
 * Materiality thresholds (EX-P22). The most specific applies: account,
 * then entity, then the default.
 */
export function ThresholdsSection(data: SettingsData) {
  const { t, tc } = useCodeT();
  const { accounts, entities, codes } = useOptions(data);
  const currency = data.view.holding.currency;
  const fields = (draft: Threshold): FieldSpec<Threshold>[] => [
    {
      name: 'scope',
      label: t('settings.fields.scope'),
      type: 'select',
      options: codes('settings.scopes', ['DEFAULT', 'ENTITY', 'ACCOUNT']),
      locked: true,
    },
    ...(draft.scope === 'DEFAULT'
      ? []
      : [
          {
            name: 'target',
            label: t('settings.fields.target'),
            type: 'select',
            options: draft.scope === 'ENTITY' ? entities : accounts,
            locked: true,
          } as FieldSpec<Threshold>,
        ]),
    { name: 'pctBps', label: t('settings.fields.pct'), type: 'percent' },
    { name: 'absCents', label: t('settings.fields.abs', { currency }), type: 'money' },
    {
      name: 'logic',
      label: t('settings.fields.logic'),
      type: 'select',
      options: codes('settings.logics', ['AND', 'OR']),
      wide: true,
      help: t('settings.thresholds.logicHelp'),
    },
  ];
  const rows = [...data.view.settings.thresholds].sort(
    (a, b) => (SCOPE_ORDER[a.scope] ?? 9) - (SCOPE_ORDER[b.scope] ?? 9) || a.target.localeCompare(b.target),
  );
  return (
    <RecordSection<Threshold>
      id="thresholds"
      kind="THRESHOLD"
      rows={rows}
      keyOf={key}
      canEdit={data.canEdit}
      fields={fields}
      blank={() => ({
        scope: 'ACCOUNT',
        target: accounts[0]?.value ?? '',
        pctBps: 500,
        absCents: 5_000_000,
        logic: 'AND',
      })}
      normalize={(next, prev) =>
        next.scope === prev.scope
          ? next
          : {
              ...next,
              target:
                next.scope === 'ENTITY'
                  ? (entities[0]?.value ?? '')
                  : next.scope === 'ACCOUNT'
                    ? (accounts[0]?.value ?? '')
                    : '',
            }
      }
      prepare={(d) => (d.scope === 'DEFAULT' ? { ...d, target: '' } : d)}
      columns={[
        { key: 'scope', header: t('settings.fields.scope'), cell: (s) => tc(`settings.scopes.${s.scope}`) },
        {
          key: 'target',
          header: t('settings.fields.target'),
          cell: (s) => s.target || '—',
          className: 'font-mono text-text-2',
        },
        { key: 'pct', header: t('settings.fields.pct'), cell: (s) => formatBps(s.pctBps), align: 'end' },
        {
          key: 'logic',
          header: t('settings.fields.logic'),
          cell: (s) => tc(`settings.logics.${s.logic}`),
          className: 'text-text-2',
        },
        {
          key: 'abs',
          header: t('settings.fields.abs', { currency }),
          cell: (s) => formatMoney(s.absCents, currency),
          align: 'end',
        },
      ]}
    />
  );
}
