import { useState } from 'react';
import type { ImpairmentHypotheses } from '@/backend/generated/ImpairmentHypotheses';
import type { ImpairmentTest } from '@/backend/generated/ImpairmentTest';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardFooter, CardHeader } from '@/components/ui/card';
import { StatusChip } from '@/components/ui/status-chip';
import { money } from '@/features/assets/format';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { ScaledField } from './scaled-field';

/** Largest cash flow accepted by the core (cents). */
const MAX_FLOW = 1_000_000_000_000;

interface Draft {
  flows: (number | null)[];
  discount: number | null;
  growth: number | null;
}

const toDraft = (d: ImpairmentHypotheses): Draft => ({
  flows: [...d.flows],
  discount: d.discountBps,
  growth: d.growthBps,
});

/** Checked hypotheses, or `null` while a field is invalid (the core checks again). */
function build(d: Draft): ImpairmentHypotheses | null {
  if (d.discount === null || d.growth === null || d.discount < 1 || d.growth >= d.discount) return null;
  const flows = d.flows.filter((f): f is number => f !== null);
  if (flows.length !== 5) return null;
  return { flows, discountBps: d.discount, growthBps: d.growth };
}

/** One cash-generating unit: its figures and the business plan entered. */
export function ImpairmentUnit(props: {
  test: ImpairmentTest;
  currency: string;
  canEdit: boolean;
  pending: boolean;
  onSave: (d: ImpairmentHypotheses) => void;
  onReset: () => void;
}) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const u = props.test;
  const [draft, setDraft] = useState<Draft>(() => toDraft(u.dcf));
  const ro = !props.canEdit;
  const result = build(draft);
  const headroom = u.valueInUse - u.carrying;
  const figures: [string, number][] = [
    ['netAssets', u.netAssets],
    ['goodwillGross', u.goodwillGross],
    ['carrying', u.carrying],
    ['discountedFlows', u.discountedFlows],
    ['terminalValue', u.terminalValue],
    ['valueInUse', u.valueInUse],
    ['headroom', headroom],
  ];
  if (u.excess > 0) figures.push(['excess', u.excess]);
  if (u.carried > 0) figures.push(['carried', u.carried]);
  return (
    <Card data-testid={`ifrs-imp-${u.entity}`}>
      <CardHeader
        title={`${t('ifrs.impairment.unit')} ${u.entity}`}
        subtitle={`${t('ifrs.impairment.goodwill')} : ${money(u.goodwill, unit)} · ${t('ifrs.impairment.interest', { value: formatBps(u.interestBps) })}`}
        action={
          <div className="flex flex-wrap items-center gap-2">
            <StatusChip tone={u.entered ? 'neutral' : 'warning'}>
              {t(u.entered ? 'ifrs.impairment.entered' : 'ifrs.impairment.prefilled')}
            </StatusChip>
            <StatusChip tone={u.impairment > 0 ? 'negative' : 'positive'}>
              <span data-testid={`ifrs-imp-${u.entity}-result`}>
                {u.impairment > 0
                  ? `${t('ifrs.impairment.impairment')} : ${money(u.impairment, unit)}`
                  : t('ifrs.impairment.pass')}
              </span>
            </StatusChip>
          </div>
        }
      />
      <CardBody>
        <div className="flex flex-col gap-6">
          <dl className="grid grid-cols-2 gap-x-6 gap-y-3 sm:grid-cols-4">
            {figures.map(([key, cents]) => (
              <div key={key} className="flex flex-col gap-0.5">
                <dt className="text-caption text-text-3">{tc(`ifrs.impairment.${key}`)}</dt>
                <dd className="tabular text-body font-medium" data-testid={`ifrs-imp-${u.entity}-${key}`}>
                  {money(cents, unit)}
                </dd>
              </div>
            ))}
          </dl>
          <div className="grid grid-cols-1 gap-4 border-t border-border pt-4 sm:grid-cols-5">
            {draft.flows.map((f, i) => (
              <ScaledField
                key={i}
                label={t('ifrs.impairment.flow', { year: String(i + 1), currency: props.currency })}
                error={t('ifrs.impairment.invalidFlow')}
                value={f}
                scale={2}
                max={MAX_FLOW}
                allowNegative
                disabled={ro}
                testId={`ifrs-imp-${u.entity}-flow-${i + 1}`}
                onValue={(v) => setDraft({ ...draft, flows: draft.flows.map((x, j) => (j === i ? v : x)) })}
              />
            ))}
          </div>
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <ScaledField
              label={t('ifrs.impairment.discount')}
              help={t('ifrs.impairment.discountHelp')}
              error={t('ifrs.impairment.invalidRate')}
              value={draft.discount}
              scale={2}
              min={1}
              max={5_000}
              disabled={ro}
              testId={`ifrs-imp-${u.entity}-discount`}
              onValue={(v) => setDraft({ ...draft, discount: v })}
            />
            <ScaledField
              label={t('ifrs.impairment.growth')}
              help={t('ifrs.impairment.growthHelp')}
              error={t('ifrs.impairment.invalidRate')}
              value={draft.growth}
              scale={2}
              max={1_000}
              allowNegative
              disabled={ro}
              testId={`ifrs-imp-${u.entity}-growth`}
              onValue={(v) => setDraft({ ...draft, growth: v })}
            />
          </div>
        </div>
      </CardBody>
      {props.canEdit ? (
        <CardFooter>
          <div className="flex w-full flex-wrap items-center justify-end gap-3">
            {!result ? <p className="text-small text-warning-text">{t('ifrs.impairment.invalid')}</p> : null}
            {u.entered ? (
              <Button
                variant="secondary"
                disabled={props.pending}
                onClick={props.onReset}
                data-testid={`ifrs-imp-${u.entity}-reset`}
              >
                {t('ifrs.impairment.reset')}
              </Button>
            ) : null}
            <Button
              disabled={!result || props.pending}
              onClick={() => result && props.onSave(result)}
              data-testid={`ifrs-imp-${u.entity}-save`}
            >
              {t('ifrs.impairment.save')}
            </Button>
          </div>
        </CardFooter>
      ) : null}
    </Card>
  );
}
