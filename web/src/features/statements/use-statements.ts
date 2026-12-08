import { keepPreviousData, useQuery } from '@tanstack/react-query';
import type { BalanceSource } from '@/backend/generated/BalanceSource';
import type { StatementsDrillRequest } from '@/backend/generated/StatementsDrillRequest';
import type { StatementsRequest } from '@/backend/generated/StatementsRequest';
import type { StatementsView } from '@/backend/generated/StatementsView';
import { rpc } from '@/project/use-project';

/** Consolidated CGNC statements N / N-1 (computed by the core). */
export function useStatements(req: StatementsRequest | null) {
  return useQuery({
    queryKey: ['statements', req],
    queryFn: () => rpc<StatementsView>({ cmd: 'statements', args: req as StatementsRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

/** Source lines of one amount of the statements. */
export function useStatementsDrill(req: StatementsDrillRequest | null) {
  return useQuery({
    queryKey: ['statements-drill', req],
    queryFn: () => rpc<BalanceSource[]>({ cmd: 'statementsDrill', args: req as StatementsDrillRequest }),
    enabled: req !== null,
  });
}
