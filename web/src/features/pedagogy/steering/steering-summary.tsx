import type { ProfitRow } from '@/backend/generated/ProfitRow';
import type { Profitability } from '@/backend/generated/Profitability';
import { formatCompact, formatInteger, formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { ppm } from '../format';
import { Stat } from '../stat-card';

/** Title-message of the steering view (DESIGN §6): margin, then what to fix. */
export function useSteeringHeadline(p: Profitability | null, critical: number): string {
  const { t, tc } = useCodeT();
  if (!p) return '';
  const scopes = p.method === 'STATISTICAL' ? p.programs : p.cohorts;
  const below = scopes.filter((r) => r.safety !== null && r.safety < 0).length;
  if (p.total.margin === null || p.total.marginRatePpm === null)
    return t('pedagogy.steering.headline.noRevenue', { critical: formatInteger(critical) });
  return t(below > 0 ? 'pedagogy.steering.headline.below' : 'pedagogy.steering.headline.covered', {
    margin: formatCompact(p.total.margin),
    rate: ppm(p.total.marginRatePpm),
    below: formatInteger(below),
    scopes: formatInteger(scopes.length),
    critical: formatInteger(critical),
    unit: tc(`pedagogy.steering.headline.units.${p.method}`),
    unitOne: tc(`pedagogy.steering.headline.unitsOne.${p.method}`),
  });
}

/** The six figures of the steering view. */
export function SteeringKpis({ total, critical }: { total: ProfitRow; critical: number }) {
  const { t, tc } = useCodeT();
  const na = t('pedagogy.steering.profit.na');
  return (
    <div
      className="grid grid-cols-2 gap-4 md:grid-cols-3 min-[87.5rem]:grid-cols-6"
      data-testid="steering-kpis"
    >
      <Stat
        label={t('pedagogy.steering.kpi.revenue')}
        value={total.coverage === 'NO_REVENUE' ? na : formatCompact(total.revenue)}
        exact={formatMoney(total.revenue)}
      />
      <Stat
        label={t('pedagogy.steering.kpi.cost')}
        value={formatCompact(total.cost)}
        exact={formatMoney(total.cost)}
      />
      <Stat
        label={t('pedagogy.steering.kpi.margin')}
        value={total.margin === null ? na : formatCompact(total.margin)}
        exact={
          total.margin === null
            ? tc(`pedagogy.steering.profit.coverage.${total.coverage}`)
            : formatMoney(total.margin)
        }
      />
      <Stat
        label={t('pedagogy.steering.kpi.rate')}
        value={total.marginRatePpm === null ? na : ppm(total.marginRatePpm)}
      />
      <Stat label={t('pedagogy.steering.kpi.headcount')} value={formatInteger(total.headcount)} />
      <Stat label={t('pedagogy.steering.kpi.critical')} value={formatInteger(critical)} />
    </div>
  );
}

/** First page of the committee mode: the message and the margin. */
export function SteeringCover({
  headline,
  total,
  method,
}: {
  headline: string;
  total: ProfitRow;
  method: string;
}) {
  const { t } = useCodeT();
  return (
    <div className="flex flex-col gap-10 border-b-2 border-rule-strong pb-10" data-testid="presenter-cover">
      <p className="kicker">
        {t('pedagogy.steering.present.cover')} · {method}
      </p>
      <p className="max-w-[60rem] text-[clamp(2rem,4.5vw,3.5rem)] title-face leading-[1.08] font-semibold text-balance text-text">
        {headline}
      </p>
      {total.margin !== null && total.marginRatePpm !== null ? (
        <div className="flex flex-wrap items-end gap-x-10 gap-y-4">
          <span
            className={`text-[clamp(4rem,10vw,8rem)] leading-none font-bold tracking-[-0.06em] tabular ${total.margin >= 0 ? 'text-positive' : 'text-negative'}`}
          >
            {ppm(total.marginRatePpm)}
          </span>
          <span className="flex flex-col gap-1 pb-3 text-body text-text-2">
            <span className="font-semibold text-text">
              {t('pedagogy.steering.present.marginLabel')} · {formatCompact(total.margin)}
            </span>
          </span>
        </div>
      ) : null}
    </div>
  );
}
