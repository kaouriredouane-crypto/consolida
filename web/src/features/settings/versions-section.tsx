import type { Version } from '@/backend/generated/Version';
import { StatusChip } from '@/components/ui/status-chip';
import { useCodeT } from '@/lib/i18n-helpers';
import type { FieldSpec } from './record-fields';
import { RecordSection } from './record-section';
import { useOptions, type SettingsData } from './settings-data';

export const VERSION_KINDS = [
  'BUDGET_INITIAL',
  'BUDGET_REVISE',
  'REALISE',
  'ATTERRISSAGE',
  'SCENARIO',
] as const;

/**
 * Data versions (PRD §4.4): the target of every import, with the rate type
 * used to convert it (EX-C31). Statuses and locking: Versions page.
 */
export function VersionsSection(data: SettingsData) {
  const { t, tc } = useCodeT();
  const { codes } = useOptions(data);
  const fields: FieldSpec<Version>[] = [
    {
      name: 'code',
      label: t('settings.fields.code'),
      type: 'text',
      maxLength: 20,
      upper: true,
      locked: true,
      mono: true,
      help: t('settings.versions.codeHelp'),
    },
    {
      name: 'kind',
      label: t('settings.versions.kind'),
      type: 'select',
      options: codes('settings.versions.kinds', VERSION_KINDS),
    },
    { name: 'label', label: t('settings.fields.label'), type: 'text', maxLength: 120, wide: true },
    {
      name: 'fiscalYear',
      label: t('settings.versions.fiscalYear'),
      type: 'int',
      min: 2000,
      max: 2100,
      help: t('settings.versions.fiscalYearHelp'),
    },
    {
      name: 'fxRateType',
      label: t('settings.versions.rateType'),
      type: 'select',
      options: codes('settings.rateTypes', ['AVG', 'CLOSE', 'BUDGET']),
      optional: true,
      emptyLabel: t('settings.versions.rateTypeDefault'),
      help: t('settings.versions.rateTypeHelp'),
    },
    {
      name: 'reference',
      label: t('settings.versions.reference'),
      type: 'select',
      options: data.view.settings.versions.map((v) => ({ value: v.code, label: `${v.code} · ${v.label}` })),
      optional: true,
      emptyLabel: t('settings.versions.referenceDefault'),
      help: t('settings.versions.referenceHelp'),
    },
  ];
  const rows = [...data.view.settings.versions].sort(
    (a, b) => b.fiscalYear - a.fiscalYear || a.code.localeCompare(b.code),
  );
  return (
    <RecordSection<Version>
      id="versions"
      kind="VERSION"
      rows={rows}
      keyOf={(v) => v.code}
      canEdit={data.canEdit}
      fields={fields}
      blank={() => ({
        code: '',
        kind: 'BUDGET_INITIAL',
        label: '',
        fiscalYear: new Date().getFullYear() + 1,
        locked: false,
        fxRateType: null,
        reference: null,
        statuses: {},
      })}
      columns={[
        {
          key: 'label',
          header: t('settings.fields.label'),
          cell: (v) => (
            <>
              {v.label} <span className="text-caption font-normal text-text-3">{v.code}</span>
            </>
          ),
        },
        {
          key: 'kind',
          header: t('settings.versions.kind'),
          cell: (v) => tc(`settings.versions.kinds.${v.kind}`),
          className: 'text-text-2',
        },
        { key: 'year', header: t('settings.versions.fiscalYear'), cell: (v) => v.fiscalYear, align: 'end' },
        {
          key: 'state',
          header: t('settings.versions.state'),
          cell: (v) =>
            v.locked ? (
              <StatusChip tone="locked">{t('settings.versions.locked')}</StatusChip>
            ) : (
              <StatusChip tone="positive">{t('settings.versions.open')}</StatusChip>
            ),
        },
      ]}
    />
  );
}
