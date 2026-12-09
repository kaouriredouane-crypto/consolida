import type { ReceivableEntity } from '@/backend/generated/ReceivableEntity';
import type { ReceivablesRequest } from '@/backend/generated/ReceivablesRequest';
import type { Version } from '@/backend/generated/Version';
import { Field, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';

/** Actual version, closing month and scope of the customer accounts. */
export function ReceivablesToolbar(props: {
  request: ReceivablesRequest;
  actuals: Version[];
  periods: string[];
  period: string | null;
  entities: ReceivableEntity[];
  onChange: (r: ReceivablesRequest) => void;
}) {
  const { t } = useCodeT();
  const { request, onChange } = props;
  return (
    <div className="grid grid-cols-1 items-end gap-4 md:grid-cols-3" data-testid="rc-toolbar">
      <Field label={t('receivables.toolbar.version')}>
        {({ id }) => (
          <Select
            id={id}
            value={request.version}
            data-testid="rc-version"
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
      <Field label={t('receivables.toolbar.period')}>
        {({ id }) => (
          <Select
            id={id}
            value={props.period ?? ''}
            disabled={props.periods.length === 0}
            data-testid="rc-period"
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
      <Field label={t('receivables.toolbar.scope')}>
        {({ id }) => (
          <Select
            id={id}
            value={request.entity ?? ''}
            data-testid="rc-scope"
            onChange={(e) => onChange({ ...request, entity: e.target.value || null })}
          >
            <option value="">{t('receivables.toolbar.group')}</option>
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
