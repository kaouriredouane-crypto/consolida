import type { Alignment } from '@/backend/generated/Alignment';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import { Field, Input, Select } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { PERIOD_KINDS, useFilters, type PeriodKind } from '@/stores/filters';
import type { ResolvedFilters } from './use-dashboard';

interface Props {
  view: SettingsView;
  structure: StructureView;
  value: ResolvedFilters;
}

/** Month, year to date, year or free range, and the last month (EX-D00). */
export function PeriodFields({ value }: { value: ResolvedFilters }) {
  const { t } = useCodeT();
  const set = useFilters((s) => s.setDashboard);
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-col gap-2">
        <span className="text-small font-medium text-text">{t('filters.periodKind')}</span>
        <SegmentedControl<PeriodKind>
          label={t('filters.periodKind')}
          value={value.period}
          onChange={(period) => set({ period })}
          testId="filter-period-kind"
          options={PERIOD_KINDS.map((p) => ({ value: p, label: t(`filters.periods.${p}`) }))}
        />
      </div>
      {value.period === 'CUSTOM' ? (
        <Field label={t('filters.from')}>
          {(p) => (
            <Input
              {...p}
              type="month"
              value={value.rangeFrom}
              max={value.month}
              onChange={(e) => e.target.value && set({ from: e.target.value })}
              data-testid="filter-from"
            />
          )}
        </Field>
      ) : null}
      {value.period !== 'YEAR' ? (
        <Field
          label={value.period === 'MONTH' ? t('filters.month') : t('filters.until')}
          help={value.period === 'CUSTOM' ? undefined : t('filters.monthHelp')}
        >
          {(p) => (
            <Input
              {...p}
              type="month"
              value={value.month}
              min={value.period === 'CUSTOM' ? undefined : value.fiscalFrom}
              max={value.period === 'CUSTOM' ? undefined : value.fiscalTo}
              onChange={(e) => e.target.value && set({ month: e.target.value })}
              data-testid="filter-month"
            />
          )}
        </Field>
      ) : null}
    </div>
  );
}

/** Reference, compared version and N-1. */
export function VersionFields({ view, value }: Omit<Props, 'structure'>) {
  const { t } = useCodeT();
  const set = useFilters((s) => s.setDashboard);
  const versions = view.settings.versions;
  const option = (code: string, label: string) => (
    <option key={code} value={code}>
      {code} · {label}
    </option>
  );
  return (
    <div className="flex flex-col gap-4">
      <Field label={t('filters.compare')}>
        {(p) => (
          <Select
            {...p}
            value={value.compare}
            // A new compared version starts on its own defaults.
            onChange={(e) => set({ compare: e.target.value, reference: '', month: '', prior: '' })}
            data-testid="filter-compare"
          >
            {versions.map((v) => option(v.code, v.label))}
          </Select>
        )}
      </Field>
      <Field label={t('filters.reference')}>
        {(p) => (
          <Select
            {...p}
            value={value.reference}
            onChange={(e) => set({ reference: e.target.value })}
            data-testid="filter-reference"
          >
            {versions.filter((v) => v.code !== value.compare).map((v) => option(v.code, v.label))}
          </Select>
        )}
      </Field>
      {value.otherYear ? <AlignmentField value={value} /> : null}
      <Field label={t('filters.prior')} help={t('filters.priorHelp')}>
        {(p) => (
          <Select
            {...p}
            value={value.prior}
            onChange={(e) => set({ prior: e.target.value })}
            data-testid="filter-prior"
          >
            <option value="-">{t('filters.none')}</option>
            {versions
              .filter((v) => v.kind === 'REALISE' && v.code !== value.compare)
              .map((v) => option(v.code, v.label))}
          </Select>
        )}
      </Field>
    </div>
  );
}

/** Months of a reference of another fiscal year: its own year, or the same months. */
function AlignmentField({ value }: { value: ResolvedFilters }) {
  const { t, locale } = useCodeT();
  const set = useFilters((s) => s.setDashboard);
  const short = (p: string) => formatPeriod(p, locale, 'short');
  return (
    <div className="flex flex-col gap-2">
      <span className="text-small font-medium text-text">{t('filters.align')}</span>
      <SegmentedControl<Alignment>
        label={t('filters.align')}
        value={value.align}
        onChange={(align) => set({ align })}
        testId="filter-align"
        options={ALIGNMENTS.map((a) => ({ value: a, label: t(`filters.alignments.${a}`) }))}
      />
      <p className="text-small text-text-2" data-testid="filter-align-help">
        {t('filters.alignHelp', {
          reference: value.reference,
          months: `${short(value.referenceFrom)} – ${short(value.referenceTo)}`,
        })}
      </p>
    </div>
  );
}

const ALIGNMENTS: Alignment[] = ['FISCAL_YEAR', 'CALENDAR'];

/** Holding, saved group or entity (PRD §6.1). */
export function PerimeterField({ view, structure, value }: Props) {
  const { t } = useCodeT();
  const set = useFilters((s) => s.setDashboard);
  // Only the groups whose entities are all visible to the user.
  const visible = new Set(structure.entities.map((n) => n.entity.code));
  const groups = view.settings.groups.filter((g) => g.members.every((m) => visible.has(m)));
  return (
    <Field label={t('filters.scope')}>
      {(p) => (
        <Select
          {...p}
          value={value.perimeter}
          onChange={(e) => set({ perimeter: e.target.value, month: '' })}
          data-testid="filter-perimeter"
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
  );
}

/** Texts of the chips of the filter bar. */
export function useFilterTexts(view: SettingsView, structure: StructureView, value: ResolvedFilters) {
  const { t, locale } = useCodeT();
  const short = (p: string) => formatPeriod(p, locale, 'short');
  const months =
    value.rangeFrom === value.rangeTo
      ? short(value.rangeTo)
      : `${short(value.rangeFrom)} – ${short(value.rangeTo)}`;
  const p = value.perimeter;
  const perimeter =
    p === 'HOLDING'
      ? t('consolidation.holding')
      : p.startsWith('G:')
        ? (view.settings.groups.find((g) => g.code === p.slice(2))?.name ?? p.slice(2))
        : (structure.entities.find((n) => n.entity.code === p.slice(2))?.entity.name ?? p.slice(2));
  return {
    period: `${t(`filters.periods.${value.period}`)} · ${months}`,
    months,
    versions:
      value.referenceFrom === value.rangeFrom && value.referenceTo === value.rangeTo
        ? t('filters.versionsText', { compare: value.compare, reference: value.reference })
        : t('filters.versionsShifted', {
            compare: value.compare,
            reference: value.reference,
            months:
              value.referenceFrom === value.referenceTo
                ? short(value.referenceTo)
                : `${short(value.referenceFrom)} – ${short(value.referenceTo)}`,
          }),
    perimeter,
  };
}
