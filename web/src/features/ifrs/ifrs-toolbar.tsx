import type { Version } from '@/backend/generated/Version';
import { Field, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';

export interface IfrsSelection {
  version: string;
  period: string | null;
}

/**
 * Version and closing month; the opening balances are always those of the
 * automatic N-1 actual (the decisions are taken on the same figures).
 */
export function IfrsToolbar(props: {
  selection: IfrsSelection;
  versions: Version[];
  periods: string[];
  period: string | null;
  opening: string;
  onChange: (s: IfrsSelection) => void;
}) {
  const { t } = useCodeT();
  const { selection, onChange } = props;
  return (
    <div className="grid grid-cols-1 items-end gap-4 md:grid-cols-3" data-testid="ifrs-toolbar">
      <Field label={t('statements.toolbar.version')}>
        {({ id }) => (
          <Select
            id={id}
            value={selection.version}
            data-testid="ifrs-version"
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
            data-testid="ifrs-period"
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
      <div className="flex flex-col gap-1.5 pb-2" data-testid="ifrs-opening">
        <span className="text-small font-medium">{t('ifrs.toolbar.opening')}</span>
        <span className="text-small text-text-2">{props.opening}</span>
      </div>
    </div>
  );
}
