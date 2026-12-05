import type { DashboardRequest } from '@/backend/generated/DashboardRequest';
import type { KpiValue } from '@/backend/generated/KpiValue';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { useKpiDetail } from '@/features/dashboard/use-analytics';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import { formatKpi } from './format';
import { TargetBadge } from './kpi-target';

interface Props {
  kpi: KpiValue;
  filters: DashboardRequest;
  labels: Labels;
}

/** The KPI by entity, then by BU of each entity, with the entity targets. */
export function KpiDetailTable({ kpi, filters, labels }: Props) {
  const { t } = useCodeT();
  const query = useKpiDetail(filters, kpi.code);
  if (query.isError) return <ErrorState onRetry={() => void query.refetch()} />;
  const data = query.data;
  if (!data) return <Skeleton className="h-32 w-full" />;
  if (data.rows.length === 0) {
    return <p className="text-small text-text-3">{t('sectorKpis.detailEmpty')}</p>;
  }
  const hasTarget = data.rows.some((r) => r.target !== null);
  return (
    <div className="-mx-1 overflow-x-auto">
      <table className="w-full min-w-[360px] text-small" data-testid="kpi-detail-table">
        <thead>
          <tr className="border-b border-border text-text-3">
            <th scope="col" className="caption-label px-1 py-2 text-start">
              {t('sectorKpis.detailScope')}
            </th>
            <th scope="col" className="caption-label px-1 py-2 text-end">
              {labels.version(data.compare)}
            </th>
            <th scope="col" className="caption-label px-1 py-2 text-end">
              {labels.version(data.reference)}
            </th>
            {hasTarget ? (
              <th scope="col" className="caption-label px-1 py-2 text-end">
                {t('sectorKpis.targetHeader')}
              </th>
            ) : null}
          </tr>
        </thead>
        <tbody>
          {data.rows.map((r) => (
            <tr
              key={`${r.isBu ? 'B' : 'E'}:${r.code}`}
              className={cn('border-b border-border last:border-0', !r.isBu && 'bg-surface-2/60')}
              data-testid={r.isBu ? 'kpi-detail-bu' : 'kpi-detail-entity'}
            >
              <th
                scope="row"
                className={cn(
                  'px-1 py-1.5 text-start',
                  r.isBu ? 'ps-4 font-normal text-text-2' : 'font-medium',
                )}
              >
                {r.isBu ? labels.bu(r.code) : labels.entity(r.code)}
              </th>
              <td className="px-1 text-end tabular">{formatKpi(data, r.compare)}</td>
              <td className="px-1 text-end tabular text-text-2">{formatKpi(data, r.reference)}</td>
              {hasTarget ? (
                <td className="px-1 text-end tabular">
                  {r.target !== null ? (
                    <span className="inline-flex items-center gap-1.5">
                      {formatKpi(data, r.target)}
                      {r.targetStatus ? <TargetBadge status={r.targetStatus} /> : null}
                    </span>
                  ) : null}
                </td>
              ) : null}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
