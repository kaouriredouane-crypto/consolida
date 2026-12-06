import type { KpiTargetStatus } from '@/backend/generated/KpiTargetStatus';
import type { KpiValue } from '@/backend/generated/KpiValue';
import { cn } from '@/lib/cn';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { formatKpi } from './format';

/** Colour of a target status (decision of 05/12/2026). */
export function statusTone(status: KpiTargetStatus): string {
  switch (status) {
    case 'MET':
    case 'WITHIN':
      return 'bg-positive/10 text-positive-text';
    case 'OUTSIDE':
      return 'bg-warning/10 text-warning-text';
    default:
      return 'bg-negative/10 text-negative-text';
  }
}

/** Badge of the position against the target. */
export function TargetBadge({ status }: { status: KpiTargetStatus }) {
  const { t } = useCodeT();
  return (
    <span
      className={cn(
        'inline-flex h-5 items-center rounded-sm px-1.5 text-caption font-semibold',
        statusTone(status),
      )}
      data-testid="kpi-target-status"
    >
      {t(`sectorKpis.targetStatus.${status}`)}
    </span>
  );
}

/** Target and benchmark lines of a KPI card. */
export function KpiTargetLines({ kpi }: { kpi: KpiValue }) {
  const { t } = useCodeT();
  if (kpi.target === null && kpi.benchmark === null) return null;
  return (
    <div className="mt-2 flex flex-col gap-1 text-caption text-text-3" data-testid="kpi-target">
      {kpi.target !== null ? (
        <p className="flex flex-wrap items-center gap-1.5 tabular">
          <span>
            {kpi.toleranceBps !== null && kpi.toleranceBps > 0
              ? t('sectorKpis.targetWithTolerance', {
                  value: formatKpi(kpi, kpi.target),
                  tolerance: formatBps(kpi.toleranceBps),
                })
              : t('sectorKpis.targetValue', { value: formatKpi(kpi, kpi.target) })}
          </span>
          {kpi.targetStatus ? <TargetBadge status={kpi.targetStatus} /> : null}
        </p>
      ) : null}
      {kpi.benchmark !== null ? (
        <p className="truncate tabular" data-testid="kpi-benchmark" title={kpi.benchmarkSource ?? undefined}>
          {kpi.benchmarkSource
            ? t('sectorKpis.benchmarkWithSource', {
                value: formatKpi(kpi, kpi.benchmark),
                source: kpi.benchmarkSource,
              })
            : t('sectorKpis.benchmarkValue', { value: formatKpi(kpi, kpi.benchmark) })}
        </p>
      ) : null}
    </div>
  );
}
