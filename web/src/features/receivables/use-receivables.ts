import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReceivablesDeleteRequest } from '@/backend/generated/ReceivablesDeleteRequest';
import type { ReceivablesRequest } from '@/backend/generated/ReceivablesRequest';
import type { ReceivablesView } from '@/backend/generated/ReceivablesView';
import { rpc } from '@/project/use-project';

const KEY = 'receivables';

/** Aged balance, debtors, DSO and reconciliation with the balance (computed by the core). */
export function useReceivables(req: ReceivablesRequest | null) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<ReceivablesView>({ cmd: 'receivables', args: req as ReceivablesRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

/** Deletes an imported ledger or aged balance (journaled by the core). */
export function useReceivablesDelete() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: ReceivablesDeleteRequest) => rpc<null>({ cmd: 'receivablesDelete', args }),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}
