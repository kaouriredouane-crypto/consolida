import { keepPreviousData, useQuery } from '@tanstack/react-query';
import type { BalanceDrillRequest } from '@/backend/generated/BalanceDrillRequest';
import type { BalanceRequest } from '@/backend/generated/BalanceRequest';
import type { BalanceSource } from '@/backend/generated/BalanceSource';
import type { BalanceView } from '@/backend/generated/BalanceView';
import { rpc } from '@/project/use-project';

/** Consolidated trial balance (computed by the core). */
export function useBalance(req: BalanceRequest | null) {
  return useQuery({
    queryKey: ['balance', req],
    queryFn: () => rpc<BalanceView>({ cmd: 'balance', args: req as BalanceRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

/** Source lines of one cell (trace back to the import batch and row). */
export function useBalanceDrill(req: BalanceDrillRequest | null) {
  return useQuery({
    queryKey: ['balance-drill', req],
    queryFn: () => rpc<BalanceSource[]>({ cmd: 'balanceDrill', args: req as BalanceDrillRequest }),
    enabled: req !== null,
  });
}
