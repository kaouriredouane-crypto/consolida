import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { GatewayRequest } from '@/backend/generated/GatewayRequest';
import type { GatewaySettings } from '@/backend/generated/GatewaySettings';
import type { GatewayView } from '@/backend/generated/GatewayView';
import type { ImportBatch } from '@/backend/generated/ImportBatch';
import type { WorkbookKind } from '@/backend/generated/WorkbookKind';
import { rpc } from '@/project/use-project';

const KEY = 'pedagogy-gateway';

/** Settings, plan and publications of the gateway (computed by the core). */
export function useGateway(req: GatewayRequest) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<GatewayView>({ cmd: 'pedagogyBridge', args: req }),
    placeholderData: keepPreviousData,
  });
}

function useRefresh() {
  const client = useQueryClient();
  return () => {
    void client.invalidateQueries({ queryKey: [KEY] });
    // A publication or a cancellation changes the full budget.
    void client.invalidateQueries();
  };
}

export function useGatewaySave() {
  const refresh = useRefresh();
  return useMutation({
    mutationFn: (args: { kind: WorkbookKind; settings: GatewaySettings }) =>
      rpc<null>({ cmd: 'pedagogyBridgeSave', args }),
    onSuccess: refresh,
  });
}

export function usePublish() {
  const refresh = useRefresh();
  return useMutation({
    mutationFn: (req: GatewayRequest) => rpc<ImportBatch>({ cmd: 'pedagogyPublish', args: req }),
    onSuccess: refresh,
  });
}

export function useCancelPublication() {
  const refresh = useRefresh();
  return useMutation({
    mutationFn: (id: number) => rpc<ImportBatch>({ cmd: 'cancelImport', args: { id } }),
    onSuccess: refresh,
  });
}
