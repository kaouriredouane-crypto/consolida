import type { PedagogyOverview } from '@/backend/generated/PedagogyOverview';
import type { Profitability } from '@/backend/generated/Profitability';
import type { WorkbookKind } from '@/backend/generated/WorkbookKind';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatCompact, formatInteger, formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { ppm } from '../format';
import { Stat } from '../stat-card';
import type { SteeringTarget } from './alert-text';
import { AlertsPanel } from './alerts-panel';
import { ProfitTable } from './profit-table';

interface SteeringViewProps {
  data: PedagogyOverview;
  kind: WorkbookKind;
  canEdit: boolean;
  onOpen: (target: Exclude<SteeringTarget, null>) => void;
}

/** Title-message of the steering view (DESIGN §6): margin, then what to fix. */
function useHeadline(p: Profitability, critical: number): string {
  const { t, tc } = useCodeT();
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

/** Steering of the teaching budget (v1.1): alerts centre and profitability. */
export function SteeringView({ data, kind, canEdit, onOpen }: SteeringViewProps) {
  const { t, tc } = useCodeT();
  const overview = kind === 'STATISTICAL' ? data.statistical : data.nominal;
  const alerts = data.alerts.filter((a) => a.method === kind);
  const critical = alerts.filter((a) => a.severity === 'CRITICAL').length;
  const p = overview?.profitability;
  const headline = useHeadline(
    p ?? { method: kind, programs: [], cohorts: [], total: emptyRow, missingFees: [] },
    critical,
  );
  if (!overview || !p) return null;
  const source = t('pedagogy.steering.source', { file: overview.source.fileName });
  const tot = p.total;
  const stat = kind === 'STATISTICAL';
  return (
    <div className="flex flex-col gap-6" data-testid="pedagogy-steering">
      <p
        data-testid="steering-headline"
        className="rounded-md border border-border bg-surface px-5 py-4 text-h2 font-semibold text-balance shadow-card"
      >
        {headline}
      </p>
      <div
        className="grid grid-cols-2 gap-4 md:grid-cols-3 min-[87.5rem]:grid-cols-6"
        data-testid="steering-kpis"
      >
        <Stat
          label={t('pedagogy.steering.kpi.revenue')}
          value={
            tot.coverage === 'NO_REVENUE' ? t('pedagogy.steering.profit.na') : formatCompact(tot.revenue)
          }
          exact={formatMoney(tot.revenue)}
        />
        <Stat
          label={t('pedagogy.steering.kpi.cost')}
          value={formatCompact(tot.cost)}
          exact={formatMoney(tot.cost)}
        />
        <Stat
          label={t('pedagogy.steering.kpi.margin')}
          value={tot.margin === null ? t('pedagogy.steering.profit.na') : formatCompact(tot.margin)}
          exact={
            tot.margin === null
              ? tc(`pedagogy.steering.profit.coverage.${tot.coverage}`)
              : formatMoney(tot.margin)
          }
        />
        <Stat
          label={t('pedagogy.steering.kpi.rate')}
          value={tot.marginRatePpm === null ? t('pedagogy.steering.profit.na') : ppm(tot.marginRatePpm)}
        />
        <Stat label={t('pedagogy.steering.kpi.headcount')} value={formatInteger(tot.headcount)} />
        <Stat label={t('pedagogy.steering.kpi.critical')} value={formatInteger(critical)} />
      </div>
      <AlertsPanel alerts={alerts} canEdit={canEdit} source={source} onOpen={onOpen} />
      {stat ? (
        <ChartFrame
          figure={t('pedagogy.steering.profit.kicker')}
          title={t('pedagogy.steering.profit.programsTitle')}
          subtitle={t('pedagogy.steering.profit.subtitle')}
          source={source}
        >
          <ProfitTable
            testId="steering-programs"
            rows={p.programs}
            total={p.total}
            head={t('pedagogy.steering.profit.col.program')}
            totalLabel={t('pedagogy.stat.pole')}
          />
        </ChartFrame>
      ) : null}
      <ChartFrame
        figure={stat ? undefined : t('pedagogy.steering.profit.kicker')}
        title={t('pedagogy.steering.profit.cohortsTitle')}
        subtitle={t('pedagogy.steering.profit.subtitle')}
        source={source}
      >
        <ProfitTable
          testId="steering-cohorts"
          rows={p.cohorts}
          total={stat ? undefined : p.total}
          head={t('pedagogy.steering.profit.col.cohort')}
          totalLabel={t('pedagogy.steering.profit.total')}
        />
      </ChartFrame>
    </div>
  );
}

const emptyRow: Profitability['total'] = {
  program: null,
  cohort: null,
  label: '',
  headcount: 0,
  fee: null,
  revenue: 0,
  cost: 0,
  coverage: 'NO_REVENUE',
  margin: null,
  marginRatePpm: null,
  costPerStudent: 0,
  breakEven: null,
  safety: null,
};
