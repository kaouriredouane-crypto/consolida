import type { DriverUnit } from '@/backend/generated/DriverUnit';
import type { ImportReport } from '@/backend/generated/ImportReport';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import type { FieldSpec } from './record-fields';
import { RecordSection } from './record-section';
import { SECTORS, useOptions, type SettingsData } from './settings-data';
import { TemplatePicker } from './template-picker';

/** Activity driver units (EX-P21), with templates by sector. */
export function DriversSection(data: SettingsData) {
  const { t, tc } = useCodeT();
  const { codes, en } = useOptions(data);
  const sectors = codes('sectorsList', SECTORS);
  const fields: FieldSpec<DriverUnit>[] = [
    {
      name: 'code',
      label: t('settings.fields.code'),
      type: 'text',
      maxLength: 20,
      upper: true,
      locked: true,
      mono: true,
    },
    { name: 'unit', label: t('settings.fields.unit'), type: 'text', maxLength: 20 },
    { name: 'labelFr', label: t('settings.fields.labelFr'), type: 'text' },
    { name: 'labelEn', label: t('settings.fields.labelEn'), type: 'text' },
    {
      name: 'aggMode',
      label: t('settings.fields.aggMode'),
      type: 'select',
      options: codes('settings.aggModes', ['SUM', 'AVG', 'LAST']),
      help: t('settings.drivers.aggHelp'),
    },
    {
      name: 'sector',
      label: t('settings.fields.sector'),
      type: 'select',
      options: sectors,
      optional: true,
      emptyLabel: t('settings.drivers.allSectors'),
    },
  ];
  return (
    <RecordSection<DriverUnit>
      id="drivers"
      kind="DRIVER"
      rows={data.view.settings.drivers}
      keyOf={(d) => d.code}
      canEdit={data.canEdit}
      fields={fields}
      blank={() => ({ code: '', labelFr: '', labelEn: '', unit: '', aggMode: 'SUM', sector: null })}
      toolbar={
        <TemplatePicker
          id="drivers"
          label={t('settings.drivers.template')}
          options={[
            { value: '', label: t('settings.drivers.allSectors') },
            ...sectors.filter((s) => ['HIGHER_EDUCATION', 'HEALTH'].includes(s.value)),
          ]}
          apply={(sector) =>
            rpc<ImportReport>({ cmd: 'applyDriverTemplate', args: { sector: sector || null } })
          }
        />
      }
      columns={[
        { key: 'code', header: t('settings.fields.code'), cell: (d) => d.code, className: 'font-mono' },
        { key: 'label', header: t('settings.fields.label'), cell: (d) => (en ? d.labelEn : d.labelFr) },
        { key: 'unit', header: t('settings.fields.unit'), cell: (d) => d.unit, className: 'text-text-2' },
        {
          key: 'agg',
          header: t('settings.fields.aggMode'),
          cell: (d) => tc(`settings.aggModes.${d.aggMode}`),
          className: 'text-text-2',
        },
        {
          key: 'sector',
          header: t('settings.fields.sector'),
          cell: (d) => (d.sector ? tc(`sectorsList.${d.sector}`) : t('settings.drivers.allSectors')),
          className: 'text-text-2',
        },
      ]}
    />
  );
}
