import { keepPreviousData, useQuery } from '@tanstack/react-query';
import type { AxisReport } from '@/backend/generated/AxisReport';
import type { BridgeReport } from '@/backend/generated/BridgeReport';
import type { BridgeTarget } from '@/backend/generated/BridgeTarget';
import type { ControlsReport } from '@/backend/generated/ControlsReport';
import type { DashboardRequest } from '@/backend/generated/DashboardRequest';
import type { HeatmapReport } from '@/backend/generated/HeatmapReport';
import type { HeatmapRows } from '@/backend/generated/HeatmapRows';
import type { TrendReport } from '@/backend/generated/TrendReport';
import { rpc } from '@/project/use-project';

const options = { placeholderData: keepPreviousData } as const;

/** D03 — variance cascade, to the compared version or to the landing. */
export function useBridgeReport(filters: DashboardRequest | null, target: BridgeTarget) {
  return useQuery({
    queryKey: ['bridge-report', filters, target],
    queryFn: () =>
      rpc<BridgeReport>({ cmd: 'bridgeReport', args: { filters: filters as DashboardRequest, target } }),
    enabled: filters !== null,
    ...options,
  });
}

/** D04 — heat map, entities or BUs × families. */
export function useHeatmapReport(filters: DashboardRequest | null, rows: HeatmapRows) {
  return useQuery({
    queryKey: ['heatmap-report', filters, rows],
    queryFn: () =>
      rpc<HeatmapReport>({ cmd: 'heatmapReport', args: { filters: filters as DashboardRequest, rows } }),
    enabled: filters !== null,
    ...options,
  });
}

/** D05 — trends over 12 or 24 months with the projected landing. */
export function useTrendReport(filters: DashboardRequest | null, months: 12 | 24) {
  return useQuery({
    queryKey: ['trend-report', filters, months],
    queryFn: () =>
      rpc<TrendReport>({ cmd: 'trendReport', args: { filters: filters as DashboardRequest, months } }),
    enabled: filters !== null,
    ...options,
  });
}

/** D06 — values of a transverse axis. */
export function useAxisReport(filters: DashboardRequest | null, axis: string | null) {
  return useQuery({
    queryKey: ['axis-report', filters, axis],
    queryFn: () =>
      rpc<AxisReport>({ cmd: 'axisReport', args: { filters: filters as DashboardRequest, axis } }),
    enabled: filters !== null,
    ...options,
  });
}

/** D09 — controls and quality. */
export function useControlsReport(filters: DashboardRequest | null) {
  return useQuery({
    queryKey: ['controls-report', filters],
    queryFn: () => rpc<ControlsReport>({ cmd: 'controlsReport', args: filters as DashboardRequest }),
    enabled: filters !== null,
    ...options,
  });
}
