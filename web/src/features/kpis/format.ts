import type { KpiValue } from '@/backend/generated/KpiValue';
import { formatBps, formatMoney, formatPoints, formatQuantity } from '@/lib/format';

/** Value of a sector indicator, in its unit. */
export function formatKpi(kpi: Pick<KpiValue, 'unit'>, value: number | null): string {
  if (value === null) return '—';
  switch (kpi.unit) {
    case 'PERCENT':
      return formatBps(value);
    case 'MONEY':
    case 'MONEY_PER_UNIT':
      return formatMoney(value);
    default:
      return formatQuantity(value);
  }
}

/** Variance of a sector indicator: points for a percentage. */
export function formatKpiVariance(kpi: KpiValue): string {
  if (kpi.variance === null) return '—';
  if (kpi.unit === 'PERCENT') return formatPoints(kpi.variance);
  const sign = kpi.variance > 0 ? '+' : kpi.variance < 0 ? '−' : '';
  return `${sign}${formatKpi(kpi, Math.abs(kpi.variance))}`;
}
