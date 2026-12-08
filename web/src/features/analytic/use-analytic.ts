import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { AnalyticRequest } from '@/backend/generated/AnalyticRequest';
import type { AnalyticRulesSaveRequest } from '@/backend/generated/AnalyticRulesSaveRequest';
import type { AnalyticView } from '@/backend/generated/AnalyticView';
import { rpc } from '@/project/use-project';

const KEY = 'analytic';

/** Rules, amounts of the « Non réparti » BU and their allocation (computed by the core). */
export function useAnalytic(req: AnalyticRequest | null) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<AnalyticView>({ cmd: 'analytic', args: req as AnalyticRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

export function useAnalyticSaveRules() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: AnalyticRulesSaveRequest) => rpc<AnalyticView>({ cmd: 'analyticSaveRules', args }),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}

export function useAnalyticApply() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: AnalyticRequest) => rpc<AnalyticView>({ cmd: 'analyticApply', args }),
    // The allocation is written to the version: every report changes.
    onSuccess: () => void client.invalidateQueries(),
  });
}
