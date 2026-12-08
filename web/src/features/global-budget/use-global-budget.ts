import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { GlobalBudgetRequest } from '@/backend/generated/GlobalBudgetRequest';
import type { GlobalBudgetSaveRequest } from '@/backend/generated/GlobalBudgetSaveRequest';
import type { GlobalBudgetView } from '@/backend/generated/GlobalBudgetView';
import type { PreviewItem } from '@/backend/generated/PreviewItem';
import type { PreviewResult } from '@/backend/generated/PreviewResult';
import { rpc } from '@/project/use-project';

const KEY = 'global-budget';

/** Version kinds that take a global budget (`BUDGET_KINDS` of the core). */
export const BUDGET_KINDS = ['BUDGET_INITIAL', 'BUDGET_REVISE', 'SCENARIO'];

/** Accounts, reference, locked amounts and entry of an entity (computed by the core). */
export function useGlobalBudget(req: GlobalBudgetRequest | null) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<GlobalBudgetView>({ cmd: 'globalBudget', args: req as GlobalBudgetRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

export function useGlobalBudgetSave() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: GlobalBudgetSaveRequest) => rpc<GlobalBudgetView>({ cmd: 'globalBudgetSave', args }),
    // The entry is written to the version: every report changes.
    onSuccess: () => void client.invalidateQueries(),
  });
}

/** Months of lines being entered: the phasing is done by the core (C6). */
export function previewLines(items: PreviewItem[]): Promise<PreviewResult[]> {
  return rpc<PreviewResult[]>({ cmd: 'globalBudgetPreview', args: { items } });
}
