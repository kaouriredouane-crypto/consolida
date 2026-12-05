import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { AxisReport } from '@/backend/generated/AxisReport';
import type { BridgeReport } from '@/backend/generated/BridgeReport';
import type { BridgeTarget } from '@/backend/generated/BridgeTarget';
import type { ControlsReport } from '@/backend/generated/ControlsReport';
import type { DashboardRequest } from '@/backend/generated/DashboardRequest';
import type { HeatmapReport } from '@/backend/generated/HeatmapReport';
import type { HeatmapRows } from '@/backend/generated/HeatmapRows';
import type { KpiDetail } from '@/backend/generated/KpiDetail';
import type { KpiPreview } from '@/backend/generated/KpiPreview';
import type { KpiPreviewRequest } from '@/backend/generated/KpiPreviewRequest';
import type { KpiReport } from '@/backend/generated/KpiReport';
import type { LineReport } from '@/backend/generated/LineReport';
import type { SavedView } from '@/backend/generated/SavedView';
import type { SaveViewRequest } from '@/backend/generated/SaveViewRequest';
import type { TrendReport } from '@/backend/generated/TrendReport';
import type { ViewResult } from '@/backend/generated/ViewResult';
import type { ViewSpec } from '@/backend/generated/ViewSpec';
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

/** D07 — sector indicators. */
export function useKpiReport(filters: DashboardRequest | null) {
  return useQuery({
    queryKey: ['kpi-report', filters],
    queryFn: () => rpc<KpiReport>({ cmd: 'kpiReport', args: filters as DashboardRequest }),
    enabled: filters !== null,
    ...options,
  });
}

/** One KPI by entity and BU (KPI card). */
export function useKpiDetail(filters: DashboardRequest | null, code: string | null) {
  return useQuery({
    queryKey: ['kpi-detail', filters, code],
    queryFn: () =>
      rpc<KpiDetail>({
        cmd: 'kpiDetail',
        args: { filters: filters as DashboardRequest, code: code ?? '' },
      }),
    enabled: filters !== null && code !== null,
  });
}

/** Check and value of a formula being written (KPI editor). */
export function useKpiPreview(req: KpiPreviewRequest | null) {
  return useQuery({
    queryKey: ['kpi-preview', req],
    queryFn: () => rpc<KpiPreview>({ cmd: 'kpiPreview', args: req as KpiPreviewRequest }),
    enabled: req !== null,
    ...options,
  });
}

/** D12 — reporting on one account (`A:…`) or family (`F:…`). */
export function useLineReport(filters: DashboardRequest | null, line: string | null) {
  return useQuery({
    queryKey: ['line-report', filters, line],
    queryFn: () =>
      rpc<LineReport>({
        cmd: 'lineReport',
        args: { filters: filters as DashboardRequest, line: line ?? '' },
      }),
    enabled: filters !== null && line !== null,
    ...options,
  });
}

/** D11 — values of a view of the view builder. */
export function useViewReport(filters: DashboardRequest | null, spec: ViewSpec | null) {
  return useQuery({
    queryKey: ['view-report', filters, spec],
    queryFn: () =>
      rpc<ViewResult>({
        cmd: 'viewReport',
        args: { filters: filters as DashboardRequest, spec: spec as ViewSpec },
      }),
    enabled: filters !== null && spec !== null,
    ...options,
  });
}

/** Saved views of the project file. */
export function useSavedViews() {
  return useQuery({ queryKey: ['saved-views'], queryFn: () => rpc<SavedView[]>({ cmd: 'listViews' }) });
}

export function useSaveView() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (req: SaveViewRequest) => rpc<SavedView>({ cmd: 'saveView', args: req }),
    onSuccess: () => void client.invalidateQueries({ queryKey: ['saved-views'] }),
  });
}

export function useDeleteView() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => rpc<null>({ cmd: 'deleteView', args: id }),
    onSuccess: () => void client.invalidateQueries({ queryKey: ['saved-views'] }),
  });
}
