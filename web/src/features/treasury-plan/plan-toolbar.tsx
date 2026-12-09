import type { PlanEntity } from '@/backend/generated/PlanEntity';
import type { PlanHorizon } from '@/backend/generated/PlanHorizon';
import type { TreasuryPlanRequest } from '@/backend/generated/TreasuryPlanRequest';
import type { Version } from '@/backend/generated/Version';
import { Field, Select } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { useCodeT } from '@/lib/i18n-helpers';

const HORIZONS: PlanHorizon[] = ['MONTHS12', 'FISCAL_YEAR', 'WEEKS13'];

/** Actual version, closing month, forecast, scope and horizon of the plan. */
export function PlanToolbar(props: {
  request: TreasuryPlanRequest;
  actuals: Version[];
  periods: string[];
  period: string | null;
  sources: string[];
  entities: PlanEntity[];
  onChange: (r: TreasuryPlanRequest) => void;
}) {
  const { t } = useCodeT();
  const { request, onChange } = props;
  return (
    <div className="flex flex-col gap-4" data-testid="tp-toolbar">
      <div className="grid grid-cols-1 items-end gap-4 md:grid-cols-2 xl:grid-cols-4">
        <Field label={t('treasuryPlan.toolbar.version')}>
          {({ id }) => (
            <Select
              id={id}
              value={request.version}
              data-testid="tp-version"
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
        <Field label={t('treasuryPlan.toolbar.period')}>
          {({ id }) => (
            <Select
              id={id}
              value={props.period ?? ''}
              disabled={props.periods.length === 0}
              data-testid="tp-period"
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
        <Field label={t('treasuryPlan.toolbar.source')}>
          {({ id }) => (
            <Select
              id={id}
              value={request.source ?? ''}
              data-testid="tp-source"
              onChange={(e) => onChange({ ...request, source: e.target.value || null })}
            >
              <option value="">{t('treasuryPlan.toolbar.auto')}</option>
              {props.sources.map((s) => (
                <option key={s} value={s}>
                  {s}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('treasuryPlan.toolbar.scope')}>
          {({ id }) => (
            <Select
              id={id}
              value={request.entity ?? ''}
              data-testid="tp-scope"
              onChange={(e) => onChange({ ...request, entity: e.target.value || null })}
            >
              <option value="">{t('treasuryPlan.toolbar.group')}</option>
              {props.entities.map((e) => (
                <option key={e.entity} value={e.entity}>
                  {e.entity} · {e.name}
                </option>
              ))}
            </Select>
          )}
        </Field>
      </div>
      <SegmentedControl
        label={t('treasuryPlan.toolbar.horizon')}
        value={request.horizon}
        testId="tp-horizon"
        options={HORIZONS.map((h) => ({ value: h, label: t(`treasuryPlan.horizons.${h}`) }))}
        onChange={(h) => onChange({ ...request, horizon: h })}
      />
    </div>
  );
}
