import type { EntityNode } from '@/backend/generated/EntityNode';
import type { Version } from '@/backend/generated/Version';
import { Field, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';

export interface Selection {
  version: string;
  entity: string;
  /** `null`: saved or default reference; `''`: none. */
  reference: string | null;
}

interface Props {
  selection: Selection;
  versions: Version[];
  entities: EntityNode[];
  /** Versions that can serve as reference (from the core). */
  references: string[];
  reference: string | null;
  allVersions: Version[];
  onChange: (s: Selection) => void;
}

/** Budget version, entity and reference version. */
export function BudgetToolbar({
  selection,
  versions,
  entities,
  references,
  reference,
  allVersions,
  onChange,
}: Props) {
  const { t } = useCodeT();
  const labelOf = (code: string) => {
    const v = allVersions.find((x) => x.code === code);
    return v ? `${v.code} · ${v.label}` : code;
  };
  return (
    <div className="grid grid-cols-1 gap-4 sm:grid-cols-3" data-testid="gb-toolbar">
      <Field label={t('globalBudget.toolbar.version')}>
        {({ id }) => (
          <Select
            id={id}
            value={selection.version}
            data-testid="gb-version"
            onChange={(e) => onChange({ ...selection, version: e.target.value, reference: null })}
          >
            {versions.map((v) => (
              <option key={v.code} value={v.code}>
                {v.code} · {v.label}
                {v.locked ? ` (${t('globalBudget.toolbar.locked')})` : ''}
              </option>
            ))}
          </Select>
        )}
      </Field>
      <Field label={t('globalBudget.toolbar.entity')}>
        {({ id }) => (
          <Select
            id={id}
            value={selection.entity}
            data-testid="gb-entity"
            onChange={(e) => onChange({ ...selection, entity: e.target.value, reference: null })}
          >
            {entities.map((n) => (
              <option key={n.entity.code} value={n.entity.code}>
                {n.entity.code} · {n.entity.name}
              </option>
            ))}
          </Select>
        )}
      </Field>
      <Field label={t('globalBudget.toolbar.reference')} help={t('globalBudget.toolbar.referenceHelp')}>
        {({ id, describedBy }) => (
          <Select
            id={id}
            aria-describedby={describedBy}
            value={reference ?? ''}
            data-testid="gb-reference"
            onChange={(e) => onChange({ ...selection, reference: e.target.value })}
          >
            <option value="">{t('globalBudget.toolbar.noReference')}</option>
            {references.map((code) => (
              <option key={code} value={code}>
                {labelOf(code)}
              </option>
            ))}
          </Select>
        )}
      </Field>
    </div>
  );
}
