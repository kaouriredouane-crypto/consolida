import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { PedagogyModelView } from '@/backend/generated/PedagogyModelView';
import type { PedagogySwitchRequest } from '@/backend/generated/PedagogySwitchRequest';
import type { PedagogyUpdateRequest } from '@/backend/generated/PedagogyUpdateRequest';
import type { SwitchReport } from '@/backend/generated/SwitchReport';
import type { WorkbookKind } from '@/backend/generated/WorkbookKind';
import { rpc } from '@/project/use-project';

/** Raw hypotheses of a method (salaries included: restricted roles). */
export function useModel(kind: WorkbookKind) {
  return useQuery({
    queryKey: ['pedagogy-model', kind],
    queryFn: () => rpc<PedagogyModelView>({ cmd: 'pedagogyModel', args: { kind } }),
  });
}

function useRefresh() {
  const client = useQueryClient();
  return () => void client.invalidateQueries();
}

export function useUpdateModel() {
  const refresh = useRefresh();
  return useMutation({
    mutationFn: (req: PedagogyUpdateRequest) => rpc<null>({ cmd: 'pedagogyUpdate', args: req }),
    onSuccess: refresh,
  });
}

export function useSwitch() {
  const refresh = useRefresh();
  return useMutation({
    mutationFn: (req: PedagogySwitchRequest) => rpc<SwitchReport>({ cmd: 'pedagogySwitch', args: req }),
    onSuccess: refresh,
  });
}
