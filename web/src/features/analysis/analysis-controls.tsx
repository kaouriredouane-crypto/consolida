import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import { Field, Input, Select } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters, type ConsolidationMode } from '@/stores/filters';
import type { AnalysisChoices } from './use-analysis';

interface Props {
  view: SettingsView;
  structure: StructureView;
  value: AnalysisChoices;
  onChange: (value: AnalysisChoices) => void;
}

/** Perimeter, months, the two versions compared and the mode. */
export function AnalysisControls({ view, structure, value, onChange }: Props) {
  const { t } = useCodeT();
  const { mode, setMode } = useFilters();
  const visible = new Set(structure.entities.map((n) => n.entity.code));
  const groups = view.settings.groups.filter((g) => g.members.every((m) => visible.has(m)));
  const versions = [...view.settings.versions].sort(
    (a, b) => b.fiscalYear - a.fiscalYear || a.code.localeCompare(b.code),
  );
  const versionSelect = (field: 'reference' | 'compare', testId: string) => (
    <Field label={t(`analysis.${field}`)}>
      {(p) => (
        <Select
          {...p}
          value={value[field]}
          onChange={(e) => onChange({ ...value, [field]: e.target.value })}
          data-testid={testId}
        >
          {versions.map((v) => (
            <option key={v.code} value={v.code}>
              {v.code} · {v.label}
            </option>
          ))}
        </Select>
      )}
    </Field>
  );
  return (
    <section
      aria-label={t('analysis.controls')}
      className="flex flex-col gap-4 rounded-md border border-border bg-surface p-4 shadow-card"
      data-testid="analysis-controls"
    >
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
        <Field label={t('filters.scope')}>
          {(p) => (
            <Select
              {...p}
              value={value.perimeter}
              onChange={(e) => onChange({ ...value, perimeter: e.target.value })}
              data-testid="analysis-perimeter"
            >
              <option value="HOLDING">{t('consolidation.holding')}</option>
              {groups.length > 0 ? (
                <optgroup label={t('consolidation.groups')}>
                  {groups.map((g) => (
                    <option key={g.code} value={`G:${g.code}`}>
                      {g.name}
                    </option>
                  ))}
                </optgroup>
              ) : null}
              <optgroup label={t('consolidation.entities')}>
                {structure.entities.map((n) => (
                  <option key={n.entity.code} value={`E:${n.entity.code}`}>
                    {n.entity.name}
                  </option>
                ))}
              </optgroup>
            </Select>
          )}
        </Field>
        <Field label={t('consolidation.from')}>
          {(p) => (
            <Input
              {...p}
              type="month"
              value={value.from}
              max={value.to}
              onChange={(e) => onChange({ ...value, from: e.target.value })}
              data-testid="analysis-from"
            />
          )}
        </Field>
        <Field label={t('consolidation.to')}>
          {(p) => (
            <Input
              {...p}
              type="month"
              value={value.to}
              min={value.from}
              onChange={(e) => onChange({ ...value, to: e.target.value })}
              data-testid="analysis-to"
            />
          )}
        </Field>
        {versionSelect('reference', 'analysis-reference')}
        {versionSelect('compare', 'analysis-compare')}
      </div>
      <div className="flex flex-wrap items-center justify-end gap-3">
        <SegmentedControl<ConsolidationMode>
          label={t('filters.mode')}
          value={mode}
          onChange={setMode}
          testId="analysis-mode"
          options={[
            { value: 'aggregated', label: t('filters.aggregated') },
            { value: 'consolidated', label: t('filters.consolidated') },
          ]}
        />
      </div>
    </section>
  );
}
