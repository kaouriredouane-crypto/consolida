import { keepPreviousData, useQuery } from '@tanstack/react-query';
import type { IfrsStatementsRequest } from '@/backend/generated/IfrsStatementsRequest';
import type { IfrsStatementsView } from '@/backend/generated/IfrsStatementsView';
import { rpc } from '@/project/use-project';

/** Consolidated IFRS statements N / N-1 and the bridge from CGNC (computed by the core). */
export function useIfrsStatements(req: IfrsStatementsRequest | null) {
  return useQuery({
    queryKey: ['ifrsStatements', req],
    queryFn: () => rpc<IfrsStatementsView>({ cmd: 'ifrsStatements', args: req as IfrsStatementsRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
    retry: false,
  });
}
