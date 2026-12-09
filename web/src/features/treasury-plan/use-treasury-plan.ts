import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { TreasuryDelayRequest } from '@/backend/generated/TreasuryDelayRequest';
import type { TreasuryFlowsRequest } from '@/backend/generated/TreasuryFlowsRequest';
import type { TreasuryPlanRequest } from '@/backend/generated/TreasuryPlanRequest';
import type { TreasuryPlanView } from '@/backend/generated/TreasuryPlanView';
import { rpc } from '@/project/use-project';

const KEY = 'treasury-plan';

/** Cash plan of a scope (computed by the core). */
export function useTreasuryPlan(req: TreasuryPlanRequest | null) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<TreasuryPlanView>({ cmd: 'treasuryPlan', args: req as TreasuryPlanRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

/** Payment delays of an entity: actual or entered (journaled by the core). */
export function useTreasuryPlanSetDelays() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: TreasuryDelayRequest) => rpc<null>({ cmd: 'treasuryPlanSetDelays', args }),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}

/** Flows entered by hand for an entity (journaled by the core). */
export function useTreasuryPlanSaveFlows() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: TreasuryFlowsRequest) => rpc<null>({ cmd: 'treasuryPlanSaveFlows', args }),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}
