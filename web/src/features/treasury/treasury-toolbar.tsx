import type { Version } from '@/backend/generated/Version';
import { Field, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';

export interface TreasurySelection {
  version: string;
  period: string | null;
}

/** Version and closing month of the treasury indicators. */
export function TreasuryToolbar(props: {
  selection: TreasurySelection;
  versions: Version[];
  periods: string[];
  period: string | null;
  onChange: (s: TreasurySelection) => void;
}) {
  const { t } = useCodeT();
  const { selection, onChange } = props;
  return (
    <div className="grid grid-cols-1 items-end gap-4 md:grid-cols-2 xl:grid-cols-3" data-testid="tr-toolbar">
      <Field label={t('statements.toolbar.version')}>
        {({ id }) => (
          <Select
            id={id}
            value={selection.version}
            data-testid="tr-version"
            onChange={(e) => onChange({ version: e.target.value, period: null })}
          >
            {props.versions.map((v) => (
              <option key={v.code} value={v.code}>
                {v.code} · {v.label}
              </option>
            ))}
          </Select>
        )}
      </Field>
      <Field label={t('statements.toolbar.period')}>
        {({ id }) => (
          <Select
            id={id}
            value={props.period ?? ''}
            disabled={props.periods.length === 0}
            data-testid="tr-period"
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
    </div>
  );
}
