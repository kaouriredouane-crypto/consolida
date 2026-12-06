import type { CustomKpi } from '@/backend/generated/CustomKpi';
import { useCodeT } from '@/lib/i18n-helpers';
import { RecordFields, type FieldSpec } from '../record-fields';
import { RecordSection } from '../record-section';
import { SECTORS, useOptions, type SettingsData } from '../settings-data';
import { FormulaEditor } from './formula-editor';
import { KpiFileToolbar } from './kpi-file-toolbar';
import { KPI_DIRECTIONS, KPI_UNITS, perCodes } from './kpi-options';

const BLANK: CustomKpi = {
  code: '',
  labelFr: '',
  labelEn: '',
  sector: 'ALL',
  unit: 'PERCENT',
  per: null,
  direction: 'UP',
  formula: '',
  readingFr: '',
  readingEn: '',
};

/** Custom KPIs of the project (EX-K03): formula checked while typing. */
export function CustomKpisSection(data: SettingsData) {
  const { t, tc } = useCodeT();
  const { codes, en } = useOptions(data);
  const sectors = [{ value: 'ALL', label: t('sectorKpis.sections.ALL') }, ...codes('sectorsList', SECTORS)];
  const fields = (k: CustomKpi): FieldSpec<CustomKpi>[] => {
    const per = perCodes(k.unit);
    const list: FieldSpec<CustomKpi>[] = [
      {
        name: 'code',
        label: t('settings.fields.code'),
        type: 'text',
        maxLength: 20,
        upper: true,
        locked: true,
        mono: true,
      },
      {
        name: 'sector',
        label: t('settings.fields.sector'),
        type: 'select',
        options: sectors,
        help: t('settings.customKpis.sectorHelp'),
      },
      { name: 'labelFr', label: t('settings.fields.labelFr'), type: 'text', maxLength: 80 },
      { name: 'labelEn', label: t('settings.fields.labelEn'), type: 'text', maxLength: 80 },
      {
        name: 'unit',
        label: t('settings.fields.unit'),
        type: 'select',
        options: codes('settings.customKpis.units', KPI_UNITS),
      },
    ];
    if (per.length > 0) {
      list.push({
        name: 'per',
        label: t('settings.customKpis.per'),
        type: 'select',
        options: codes('kpiPer', per),
      });
    }
    list.push({
      name: 'direction',
      label: t('settings.customKpis.direction'),
      type: 'select',
      options: codes('settings.customKpis.directions', KPI_DIRECTIONS),
      wide: per.length === 0,
    });
    return list;
  };
  const readings: FieldSpec<CustomKpi>[] = [
    {
      name: 'readingFr',
      label: t('settings.customKpis.readingFr'),
      type: 'text',
      maxLength: 300,
      wide: true,
    },
    {
      name: 'readingEn',
      label: t('settings.customKpis.readingEn'),
      type: 'text',
      maxLength: 300,
      wide: true,
    },
  ];
  const normalize = (next: CustomKpi, previous: CustomKpi): CustomKpi => {
    if (next.unit === previous.unit) return next;
    const per = perCodes(next.unit);
    return { ...next, per: per.length > 0 ? (per[0] ?? null) : null };
  };
  return (
    <RecordSection<CustomKpi>
      id="customKpis"
      kind="CUSTOM_KPI"
      rows={data.view.settings.customKpis}
      keyOf={(k) => k.code}
      canEdit={data.canEdit}
      blank={() => ({ ...BLANK })}
      minWidth={720}
      toolbar={<KpiFileToolbar />}
      renderForm={(draft, setDraft, isNew, setValidity) => (
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div className="sm:col-span-2">
            <RecordFields
              fields={fields(draft)}
              value={draft}
              isNew={isNew}
              onChange={(next) => setDraft(normalize(next, draft))}
              onValidity={setValidity}
            />
          </div>
          <FormulaEditor
            data={data}
            formula={draft.formula}
            unit={draft.unit}
            sector={draft.sector}
            onChange={(formula) => setDraft({ ...draft, formula })}
          />
          <div className="sm:col-span-2">
            <RecordFields
              fields={readings}
              value={draft}
              isNew={isNew}
              onChange={setDraft}
              onValidity={setValidity}
            />
          </div>
        </div>
      )}
      columns={[
        { key: 'code', header: t('settings.fields.code'), cell: (k) => k.code, className: 'font-mono' },
        { key: 'label', header: t('settings.fields.label'), cell: (k) => (en ? k.labelEn : k.labelFr) },
        {
          key: 'sector',
          header: t('settings.fields.sector'),
          cell: (k) => (k.sector === 'ALL' ? t('sectorKpis.sections.ALL') : tc(`sectorsList.${k.sector}`)),
          className: 'text-text-2',
        },
        {
          key: 'formula',
          header: t('settings.customKpis.formula'),
          cell: (k) => (
            <span className="block max-w-[360px] truncate" title={k.formula}>
              {k.formula}
            </span>
          ),
          className: 'font-mono text-small text-text-2',
        },
      ]}
    />
  );
}
