import type { AssetEntity } from '@/backend/generated/AssetEntity';
import type { AssetsRequest } from '@/backend/generated/AssetsRequest';
import type { Version } from '@/backend/generated/Version';
import { Field, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';

/** Actual version, closing month and scope of the table of fixed assets. */
export function AssetsToolbar(props: {
  request: AssetsRequest;
  actuals: Version[];
  periods: string[];
  period: string | null;
  entities: AssetEntity[];
  onChange: (r: AssetsRequest) => void;
}) {
  const { t } = useCodeT();
  const { request, onChange } = props;
  return (
    <div className="grid grid-cols-1 items-end gap-4 md:grid-cols-3" data-testid="as-toolbar">
      <Field label={t('assets.toolbar.version')}>
        {({ id }) => (
          <Select
            id={id}
            value={request.version}
            data-testid="as-version"
            onChange={(e) => onChange({ ...request, version: e.target.value, period: null })}
          >
            {props.actuals.map((v) => (
              <option key={v.code} value={v.code}>
                {v.code} · {v.label}
              </option>
            ))}
          </Select>
        )}
      </Field>
      <Field label={t('assets.toolbar.period')}>
        {({ id }) => (
          <Select
            id={id}
            value={props.period ?? ''}
            disabled={props.periods.length === 0}
            data-testid="as-period"
            onChange={(e) => onChange({ ...request, period: e.target.value || null })}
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
      <Field label={t('assets.toolbar.scope')}>
        {({ id }) => (
          <Select
            id={id}
            value={request.entity ?? ''}
            data-testid="as-scope"
            onChange={(e) => onChange({ ...request, entity: e.target.value || null })}
          >
            <option value="">{t('assets.toolbar.group')}</option>
            {props.entities.map((e) => (
              <option key={e.entity} value={e.entity}>
                {e.entity} · {e.name}
              </option>
            ))}
          </Select>
        )}
      </Field>
    </div>
  );
}
