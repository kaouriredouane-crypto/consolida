import { keepPreviousData, useQuery } from '@tanstack/react-query';
import type { CgncDashboardView } from '@/backend/generated/CgncDashboardView';
import type { StatementsRequest } from '@/backend/generated/StatementsRequest';
import { rpc } from '@/project/use-project';

/** Consolidated dashboard N / N-1 (computed by the core). */
export function useCgncDashboard(req: StatementsRequest | null) {
  return useQuery({
    queryKey: ['dashboard-cgnc', req],
    queryFn: () => rpc<CgncDashboardView>({ cmd: 'dashboardCgnc', args: req as StatementsRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}
