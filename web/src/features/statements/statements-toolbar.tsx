import type { Version } from '@/backend/generated/Version';
import { Field, Select } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { useCodeT } from '@/lib/i18n-helpers';

export type StatementsTab = 'sheet' | 'income';

export interface StatementsSelection {
  version: string;
  period: string | null;
  /** `null`: automatic; `''`: none. */
  compare: string | null;
  tab: StatementsTab;
}

const NONE = '__none__';

/** Version, closing month, comparative version and statement shown. */
export function StatementsToolbar(props: {
  selection: StatementsSelection;
  versions: Version[];
  periods: string[];
  period: string | null;
  compare: string | null;
  onChange: (s: StatementsSelection) => void;
  /** Shows the balance sheet / CPC switch (the statements page). */
  showTab?: boolean;
  /** Prefix of the test ids. */
  testPrefix?: string;
}) {
  const { t } = useCodeT();
  const { selection, onChange, showTab = true } = props;
  const tid = (name: string) => `${props.testPrefix ?? 'st'}-${name}`;
  return (
    <div
      className={`grid grid-cols-1 items-end gap-4 md:grid-cols-2 ${showTab ? 'xl:grid-cols-[1fr_1fr_1fr_auto]' : 'xl:grid-cols-3'}`}
      data-testid={tid('toolbar')}
    >
      <Field label={t('statements.toolbar.version')}>
        {({ id }) => (
          <Select
            id={id}
            value={selection.version}
            data-testid={tid('version')}
            onChange={(e) => onChange({ ...selection, version: e.target.value, period: null, compare: null })}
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
            data-testid={tid('period')}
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
      <Field label={t('statements.toolbar.compare')}>
        {({ id }) => (
          <Select
            id={id}
            value={props.compare ?? NONE}
            data-testid={tid('compare')}
            onChange={(e) =>
              onChange({ ...selection, compare: e.target.value === NONE ? '' : e.target.value })
            }
          >
            <option value={NONE}>{t('statements.toolbar.noCompare')}</option>
            {props.versions
              .filter((v) => v.code !== selection.version)
              .map((v) => (
                <option key={v.code} value={v.code}>
                  {v.code} · {v.label}
                </option>
              ))}
          </Select>
        )}
      </Field>
      {showTab ? (
        <SegmentedControl
          label={t('statements.toolbar.statement')}
          value={selection.tab}
          testId="st-tab"
          options={[
            { value: 'sheet', label: t('statements.tabs.sheet') },
            { value: 'income', label: t('statements.tabs.income') },
          ]}
          onChange={(tab) => onChange({ ...selection, tab })}
        />
      ) : null}
    </div>
  );
}
