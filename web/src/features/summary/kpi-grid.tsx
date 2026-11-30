import { useNavigate } from '@tanstack/react-router';
import type { Kpi } from '@/backend/generated/Kpi';
import { KpiCard } from '@/components/ui/kpi-card';
import { formatBps, formatCents, formatCompact, formatPoints, formatUnits } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/** Whole MAD → compact display on integers (`30,7 M MAD`). */
function compactUnits(units: number): string {
  return formatCompact(units * 100);
}

export function formatKpiValue(kpi: Kpi, value: number): string {
  switch (kpi.unit) {
    case 'PERCENT':
      return formatBps(value);
    case 'MONEY_PER_STUDENT':
      return formatUnits(value);
    default:
      return compactUnits(value);
  }
}

function formatKpiVariance(kpi: Kpi): string {
  if (kpi.unit === 'PERCENT') return formatPoints(kpi.variance);
  const sign = kpi.variance > 0 ? '+' : kpi.variance < 0 ? '\u2212' : '';
  const abs = Math.abs(kpi.variance);
  return `${sign}${kpi.unit === 'MONEY_PER_STUDENT' ? formatUnits(abs) : compactUnits(abs)}`;
}

/** The 6 key indicators of the executive summary (EX-D01). */
export function KpiGrid({ kpis, mobile = false }: { kpis: Kpi[]; mobile?: boolean }) {
  const { tc } = useCodeT();
  const navigate = useNavigate();
  return (
    <div
      className={
        mobile
          ? 'relative -mx-4 flex snap-x snap-mandatory gap-3 overflow-x-auto px-4 pb-2 md:hidden'
          : 'hidden grid-cols-2 gap-6 md:grid xl:grid-cols-3'
      }
      data-testid={mobile ? 'kpi-carousel' : 'kpi-grid'}
    >
      {kpis.map((kpi) => (
        <KpiCard
          key={kpi.code}
          className={mobile ? 'w-[78%] shrink-0 snap-start' : ''}
          label={tc(`kpis.${kpi.code}`)}
          value={formatKpiValue(kpi, kpi.actual)}
          exact={kpi.unit === 'MONEY' ? `${formatCents(kpi.actual * 100)} MAD` : undefined}
          variance={formatKpiVariance(kpi)}
          variancePct={kpi.unit === 'PERCENT' ? undefined : formatBps(kpi.varianceBps, { signed: true })}
          favorable={kpi.favorable}
          up={kpi.variance >= 0}
          budget={formatKpiValue(kpi, kpi.budget)}
          sparkActual={kpi.sparkActual}
          sparkBudget={kpi.sparkBudget}
          onDetails={kpi.unit === 'MONEY' ? () => void navigate({ to: '/pnl' }) : undefined}
        />
      ))}
    </div>
  );
}
