import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { IfrsDividendRequest } from '@/backend/generated/IfrsDividendRequest';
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

/** Enters, changes or removes the dividend declared by an entity (group control only). */
export function useIfrsDividendSave() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: IfrsDividendRequest) => rpc<null>({ cmd: 'ifrsDividendSave', args }),
    onSuccess: () => void client.invalidateQueries({ queryKey: ['ifrsStatements'] }),
  });
}
