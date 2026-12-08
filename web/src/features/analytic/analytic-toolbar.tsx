import type { EntityNode } from '@/backend/generated/EntityNode';
import type { Version } from '@/backend/generated/Version';
import { Field, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';

export interface Selection {
  version: string;
  entity: string;
}

/** Version (budget or actuals) and entity. */
export function AnalyticToolbar(props: {
  selection: Selection;
  versions: Version[];
  entities: EntityNode[];
  onChange: (s: Selection) => void;
}) {
  const { t } = useCodeT();
  const { selection, onChange } = props;
  return (
    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2" data-testid="an-toolbar">
      <Field label={t('analytic.toolbar.version')}>
        {({ id }) => (
          <Select
            id={id}
            value={selection.version}
            data-testid="an-version"
            onChange={(e) => onChange({ ...selection, version: e.target.value })}
          >
            {props.versions.map((v) => (
              <option key={v.code} value={v.code}>
                {v.code} · {v.label}
                {v.locked ? ` (${t('analytic.toolbar.locked')})` : ''}
              </option>
            ))}
          </Select>
        )}
      </Field>
      <Field label={t('analytic.toolbar.entity')}>
        {({ id }) => (
          <Select
            id={id}
            value={selection.entity}
            data-testid="an-entity"
            onChange={(e) => onChange({ ...selection, entity: e.target.value })}
          >
            {props.entities.map((n) => (
              <option key={n.entity.code} value={n.entity.code}>
                {n.entity.code} · {n.entity.name}
              </option>
            ))}
          </Select>
        )}
      </Field>
    </div>
  );
}
