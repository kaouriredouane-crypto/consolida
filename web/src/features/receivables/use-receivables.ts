import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { DunningSaveRequest } from '@/backend/generated/DunningSaveRequest';
import type { ProvisionGridRequest } from '@/backend/generated/ProvisionGridRequest';
import type { ProvisionRuleRequest } from '@/backend/generated/ProvisionRuleRequest';
import type { ReceivablesDeleteRequest } from '@/backend/generated/ReceivablesDeleteRequest';
import type { ReceivablesRequest } from '@/backend/generated/ReceivablesRequest';
import type { ReceivablesView } from '@/backend/generated/ReceivablesView';
import type { Request } from '@/backend/generated/Request';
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

function useSave<A>(send: (args: A) => Request) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: A) => rpc<null>(send(args)),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}

/** Saves the provision grid (group roles only; checked and journaled by the core). */
export const useProvisionGridSave = () =>
  useSave((args: ProvisionGridRequest) => ({ cmd: 'provisionGridSave', args }));
/** Sets or removes the provision exception of a customer. */
export const useProvisionRuleSave = () =>
  useSave((args: ProvisionRuleRequest) => ({ cmd: 'provisionRuleSave', args }));
/** Records or clears the last reminder sent to a customer. */
export const useDunningSave = () => useSave((args: DunningSaveRequest) => ({ cmd: 'dunningSave', args }));
