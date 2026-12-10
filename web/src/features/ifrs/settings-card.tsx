import { useState } from 'react';
import type { Settings } from '@/backend/generated/Settings';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardFooter, CardHeader } from '@/components/ui/card';
import { Field, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { fromDraft, HypothesesFields, toDraft, type HypoDraft } from './hypotheses-fields';
import { ScaledField } from './scaled-field';

const GROUP = '';

interface Draft {
  tax: number | null;
  months: number | null;
  rate: number | null;
  /** Rate of each entity; `null`: the group rate. */
  entityTax: Record<string, number | null>;
  group: HypoDraft;
  /** Own hypotheses of the entities. */
  entityHypo: Record<string, HypoDraft>;
}

function build(d: Draft, impairment: Settings['impairment']): Settings | null {
  const hypotheses = fromDraft(d.group);
  if (d.tax === null || d.months === null || d.rate === null || !hypotheses) return null;
  const entityHypotheses: Settings['entityHypotheses'] = {};
  for (const [e, h] of Object.entries(d.entityHypo)) {
    const v = fromDraft(h);
    if (!v) return null;
    entityHypotheses[e] = v;
  }
  const entityTaxBps: Settings['entityTaxBps'] = {};
  for (const [e, v] of Object.entries(d.entityTax)) if (v !== null) entityTaxBps[e] = v;
  return {
    taxRateBps: d.tax,
    entityTaxBps,
    estimateMonths: d.months,
    estimateRateBps: d.rate,
    hypotheses,
    entityHypotheses,
    impairment,
  };
}

/** Deferred tax rates, the 6131 estimate and the IAS 19 hypotheses (group and per entity). */
export function SettingsCard(props: {
  settings: Settings;
  entities: string[];
  canEdit: boolean;
  pending: boolean;
  error: string | null;
  onSave: (s: Settings) => void;
}) {
  const { t } = useCodeT();
  const s = props.settings;
  const [scope, setScope] = useState(GROUP);
  const [draft, setDraft] = useState<Draft>(() => ({
    tax: s.taxRateBps,
    months: s.estimateMonths,
    rate: s.estimateRateBps,
    entityTax: Object.fromEntries(props.entities.map((e) => [e, s.entityTaxBps[e] ?? null])),
    group: toDraft(s.hypotheses),
    entityHypo: Object.fromEntries(Object.entries(s.entityHypotheses).map(([e, h]) => [e, toDraft(h)])),
  }));
  const ro = !props.canEdit;
  const result = build(draft, s.impairment);
  const own = scope !== GROUP ? draft.entityHypo[scope] : undefined;
  return (
    <Card>
      <CardHeader
        title={t('ifrs.settings.title')}
        subtitle={props.canEdit ? t('ifrs.settings.subtitle') : t('ifrs.settings.readOnly')}
      />
      <CardBody>
        <div className="flex flex-col gap-6">
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
            <ScaledField
              label={t('ifrs.settings.tax')}
              help={t('ifrs.settings.taxHelp')}
              error={t('ifrs.hypotheses.invalidRate')}
              value={draft.tax}
              scale={2}
              max={10_000}
              disabled={ro}
              testId="ifrs-set-tax"
              onValue={(v) => setDraft({ ...draft, tax: v })}
            />
            <ScaledField
              label={t('ifrs.settings.estimateMonths')}
              help={t('ifrs.settings.estimateHelp')}
              error={t('ifrs.leaseDialog.invalidMonths')}
              value={draft.months}
              scale={0}
              min={1}
              max={1_200}
              disabled={ro}
              testId="ifrs-set-months"
              onValue={(v) => setDraft({ ...draft, months: v })}
            />
            <ScaledField
              label={t('ifrs.settings.estimateRate')}
              error={t('ifrs.hypotheses.invalidRate')}
              value={draft.rate}
              scale={2}
              max={10_000}
              disabled={ro}
              testId="ifrs-set-rate"
              onValue={(v) => setDraft({ ...draft, rate: v })}
            />
          </div>
          <div className="flex flex-col gap-4 border-t border-border pt-4">
            <Field label={t('ifrs.settings.scope')} help={t('ifrs.settings.scopeHelp')}>
              {({ id, describedBy }) => (
                <Select
                  id={id}
                  value={scope}
                  aria-describedby={describedBy}
                  data-testid="ifrs-set-scope"
                  onChange={(e) => setScope(e.target.value)}
                >
                  <option value={GROUP}>{t('ifrs.settings.group')}</option>
                  {props.entities.map((e) => (
                    <option key={e} value={e}>
                      {e}
                    </option>
                  ))}
                </Select>
              )}
            </Field>
            {scope !== GROUP ? (
              <div className="grid grid-cols-1 gap-4 sm:grid-cols-2" key={`tax-${scope}`}>
                <ScaledField
                  label={t('ifrs.settings.entityTax', { entity: scope })}
                  help={t('ifrs.settings.entityTaxHelp')}
                  error={t('ifrs.hypotheses.invalidRate')}
                  value={draft.entityTax[scope] ?? null}
                  scale={2}
                  max={10_000}
                  disabled={ro}
                  testId="ifrs-set-entity-tax"
                  onValue={(v) => setDraft({ ...draft, entityTax: { ...draft.entityTax, [scope]: v } })}
                />
                <label className="flex items-center gap-2 self-center text-small">
                  <input
                    type="checkbox"
                    className="size-4 accent-[var(--accent)]"
                    checked={own !== undefined}
                    disabled={ro}
                    data-testid="ifrs-set-own"
                    onChange={(e) => {
                      const next = Object.fromEntries(
                        Object.entries(draft.entityHypo).filter(([k]) => k !== scope),
                      );
                      if (e.target.checked) next[scope] = draft.group;
                      setDraft({ ...draft, entityHypo: next });
                    }}
                  />
                  {t('ifrs.settings.own')}
                </label>
              </div>
            ) : null}
            {scope === GROUP || own ? (
              <HypothesesFields
                key={`hypo-${scope}-${own ? 'own' : 'group'}`}
                draft={own ?? draft.group}
                disabled={ro}
                onChange={(h) =>
                  setDraft(
                    scope === GROUP
                      ? { ...draft, group: h }
                      : { ...draft, entityHypo: { ...draft.entityHypo, [scope]: h } },
                  )
                }
              />
            ) : (
              <p className="text-small text-text-2" data-testid="ifrs-set-inherits">
                {t('ifrs.settings.inherits')}
              </p>
            )}
          </div>
        </div>
      </CardBody>
      {props.canEdit ? (
        <CardFooter>
          <div className="flex w-full flex-wrap items-center justify-end gap-3">
            {props.error ? <p className="text-small text-negative">{props.error}</p> : null}
            {!result ? <p className="text-small text-warning-text">{t('ifrs.settings.invalid')}</p> : null}
            <Button
              disabled={!result || props.pending}
              onClick={() => result && props.onSave(result)}
              data-testid="ifrs-set-save"
            >
              {t('ifrs.settings.save')}
            </Button>
          </div>
        </CardFooter>
      ) : null}
    </Card>
  );
}
