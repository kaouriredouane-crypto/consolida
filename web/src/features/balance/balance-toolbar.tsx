import type { Version } from '@/backend/generated/Version';
import { Field, Select } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { useCodeT } from '@/lib/i18n-helpers';

export interface BalanceSelection {
  version: string;
  period: string | null;
  depth: 1 | 2 | 3 | 4;
}

const DEPTHS = ['1', '2', '3', '4'] as const;

/** Version, closing month and level of detail (class … account). */
export function BalanceToolbar(props: {
  selection: BalanceSelection;
  versions: Version[];
  periods: string[];
  period: string | null;
  onChange: (s: BalanceSelection) => void;
}) {
  const { t } = useCodeT();
  const { selection, onChange } = props;
  return (
    <div className="grid grid-cols-1 items-end gap-4 md:grid-cols-[1fr_1fr_auto]" data-testid="bal-toolbar">
      <Field label={t('balance.toolbar.version')}>
        {({ id }) => (
          <Select
            id={id}
            value={selection.version}
            data-testid="bal-version"
            onChange={(e) => onChange({ ...selection, version: e.target.value, period: null })}
          >
            {props.versions.map((v) => (
              <option key={v.code} value={v.code}>
                {v.code} · {v.label}
              </option>
            ))}
          </Select>
        )}
      </Field>
      <Field label={t('balance.toolbar.period')}>
        {({ id }) => (
          <Select
            id={id}
            value={props.period ?? ''}
            disabled={props.periods.length === 0}
            data-testid="bal-period"
            onChange={(e) => onChange({ ...selection, period: e.target.value || null })}
          >
            {props.periods.length === 0 ? <option value="">—</option> : null}
            {props.periods.map((p) => (
              <option key={p} value={p}>
                {p}
              </option>
            ))}
          </Select>
        )}
      </Field>
      <SegmentedControl
        label={t('balance.toolbar.depth')}
        value={String(selection.depth) as (typeof DEPTHS)[number]}
        testId="bal-depth"
        options={DEPTHS.map((d) => ({ value: d, label: t(`balance.depth.${d}`) }))}
        onChange={(d) => onChange({ ...selection, depth: Number(d) as BalanceSelection['depth'] })}
      />
    </div>
  );
}
