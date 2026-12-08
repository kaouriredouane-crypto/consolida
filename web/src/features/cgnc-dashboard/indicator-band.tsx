import type { CgncIndicator } from '@/backend/generated/CgncIndicator';
import { VarianceChip } from '@/components/ui/variance';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { indicatorDelta, indicatorValue } from './format';

/** Groups of the band, in the order shown. */
export const GROUPS: { key: string; indicators: string[] }[] = [
  { key: 'activity', indicators: ['revenue', 'valueAdded', 'ebitda', 'netResult', 'caf'] },
  {
    key: 'structure',
    indicators: [
      'workingCapital',
      'workingCapitalRequirement',
      'netCash',
      'autonomy',
      'gearing',
      'liquidity',
    ],
  },
  { key: 'profitability', indicators: ['roe', 'ebitdaMargin', 'netMargin'] },
];

function Cell({ indicator }: { indicator: CgncIndicator }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const label = tc(`cgncDashboard.indicators.${indicator.key}`);
  const delta = indicator.delta;
  return (
    <article
      className="flex min-w-0 flex-col border-t border-border px-4 py-4"
      aria-label={label}
      data-testid={`cd-kpi-${indicator.key}`}
    >
      <h4 className="caption-label line-clamp-2 text-balance text-text-2" title={label}>
        {label}
      </h4>
      <p className="mt-2 text-h2 font-semibold tracking-[-0.02em] text-text tabular">
        {indicatorValue(indicator.kind, indicator.value, unit)}
      </p>
      <div className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-1">
        {delta !== null && delta !== 0 && indicator.favorable !== null ? (
          <VarianceChip favorable={indicator.favorable} up={delta > 0}>
            {indicatorDelta(indicator, unit)}
          </VarianceChip>
        ) : delta !== null ? (
          <span className="text-small font-semibold text-text-2 tabular">
            {indicatorDelta(indicator, unit)}
          </span>
        ) : null}
        <span className="text-caption text-text-3 tabular">
          {t('cgncDashboard.previous', { value: indicatorValue(indicator.kind, indicator.previous, unit) })}
        </span>
      </div>
    </article>
  );
}

/** Key indicators N with their change on N-1, by group. */
export function IndicatorBand({ indicators }: { indicators: CgncIndicator[] }) {
  const { tc } = useCodeT();
  return (
    <div className="flex flex-col gap-6" data-testid="cd-indicators">
      {GROUPS.map((g) => {
        const items = g.indicators
          .map((k) => indicators.find((i) => i.key === k))
          .filter((i): i is CgncIndicator => i !== undefined);
        return (
          <section key={g.key} aria-labelledby={`cd-group-${g.key}`} className="border-t border-rule-strong">
            <h3 id={`cd-group-${g.key}`} className="kicker pt-3">
              {tc(`cgncDashboard.groups.${g.key}`)}
            </h3>
            <div className="grid grid-cols-2 md:grid-cols-3 xl:grid-cols-6">
              {items.map((i) => (
                <Cell key={i.key} indicator={i} />
              ))}
            </div>
          </section>
        );
      })}
    </div>
  );
}
