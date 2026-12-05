import type { KpiTarget } from '@/backend/generated/KpiTarget';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { scaledToText } from '@/lib/parse-input';
import { RecordFields, type FieldSpec } from '../record-fields';
import { RecordSection } from '../record-section';
import { useOptions, type SettingsData } from '../settings-data';
import { useKpiName, useKpiOptions } from './kpi-options';
import { OptionalNumber } from './optional-number';

/** Targets and external benchmarks, for all entities or one entity. */
export function KpiTargetsSection(data: SettingsData) {
  const { t } = useCodeT();
  const { entities } = useOptions(data);
  const kpis = useKpiOptions(data);
  const kpiName = useKpiName(data);
  const all = t('settings.kpiTargets.allEntities');
  const fields: FieldSpec<KpiTarget>[] = [
    {
      name: 'kpi',
      label: t('settings.kpiTargets.kpi'),
      type: 'select',
      options: kpis,
      locked: true,
      wide: true,
    },
    {
      name: 'entity',
      label: t('settings.fields.entity'),
      type: 'select',
      options: [{ value: '', label: all }, ...entities],
      locked: true,
      wide: true,
      help: t('settings.kpiTargets.entityHelp'),
    },
  ];
  const tolerance: FieldSpec<KpiTarget>[] = [
    {
      name: 'toleranceBps',
      label: t('settings.kpiTargets.tolerance'),
      type: 'percent',
      help: t('settings.kpiTargets.toleranceHelp'),
    },
    {
      name: 'benchmarkSource',
      label: t('settings.kpiTargets.source'),
      type: 'text',
      maxLength: 120,
      help: t('settings.kpiTargets.sourceHelp'),
    },
  ];
  const value = (v: number | null) => (v === null ? '—' : scaledToText(v));
  return (
    <RecordSection<KpiTarget>
      id="kpiTargets"
      kind="KPI_TARGET"
      rows={data.view.settings.kpiTargets}
      keyOf={(k) => `${k.kpi}:${k.entity}`}
      canEdit={data.canEdit}
      blank={() => ({
        kpi: kpis[0]?.value ?? '',
        entity: '',
        target: null,
        toleranceBps: 500,
        benchmark: null,
        benchmarkSource: '',
      })}
      minWidth={720}
      renderForm={(draft, setDraft, isNew, setValidity) => (
        <div className="flex flex-col gap-4">
          <RecordFields
            fields={fields}
            value={draft}
            isNew={isNew}
            onChange={setDraft}
            onValidity={setValidity}
          />
          <p className="text-caption text-text-2">{t('settings.kpiTargets.unitHelp')}</p>
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <OptionalNumber
              label={t('settings.kpiTargets.target')}
              help={t('settings.kpiTargets.targetHelp')}
              value={draft.target}
              onChange={(target) => setDraft({ ...draft, target })}
              onValidity={(ok) => setValidity('target', ok)}
              testId="field-target"
            />
            <OptionalNumber
              label={t('settings.kpiTargets.benchmark')}
              value={draft.benchmark}
              onChange={(benchmark) => setDraft({ ...draft, benchmark })}
              onValidity={(ok) => setValidity('benchmark', ok)}
              testId="field-benchmark"
            />
          </div>
          <RecordFields
            fields={tolerance}
            value={draft}
            isNew={isNew}
            onChange={setDraft}
            onValidity={setValidity}
          />
        </div>
      )}
      columns={[
        { key: 'kpi', header: t('settings.kpiTargets.kpi'), cell: (k) => kpiName(k.kpi) },
        {
          key: 'entity',
          header: t('settings.fields.entity'),
          cell: (k) => k.entity || all,
          className: 'text-text-2',
        },
        {
          key: 'target',
          header: t('settings.kpiTargets.target'),
          cell: (k) => value(k.target),
          align: 'end',
        },
        {
          key: 'tolerance',
          header: t('settings.kpiTargets.tolerance'),
          cell: (k) => (k.target === null ? '—' : `± ${formatBps(k.toleranceBps)}`),
          align: 'end',
        },
        {
          key: 'benchmark',
          header: t('settings.kpiTargets.benchmark'),
          cell: (k) => value(k.benchmark),
          align: 'end',
        },
        {
          key: 'source',
          header: t('settings.kpiTargets.source'),
          cell: (k) => k.benchmarkSource || '—',
          className: 'text-text-2',
        },
      ]}
    />
  );
}
