import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { BalanceSource } from '@/backend/generated/BalanceSource';
import type { TreasuryDrillRequest } from '@/backend/generated/TreasuryDrillRequest';
import type { TreasuryRequest } from '@/backend/generated/TreasuryRequest';
import type { TreasuryVatRequest } from '@/backend/generated/TreasuryVatRequest';
import type { TreasuryView } from '@/backend/generated/TreasuryView';
import { rpc } from '@/project/use-project';

const KEY = 'treasury';

/** Treasury indicators of a closing month (computed by the core). */
export function useTreasury(req: TreasuryRequest | null) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<TreasuryView>({ cmd: 'treasury', args: req as TreasuryRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

/** Source lines of one treasury amount. */
export function useTreasuryDrill(req: TreasuryDrillRequest | null) {
  return useQuery({
    queryKey: [`${KEY}-drill`, req],
    queryFn: () => rpc<BalanceSource[]>({ cmd: 'treasuryDrill', args: req as TreasuryDrillRequest }),
    enabled: req !== null,
  });
}

/** Changes the VAT rate of an entity (journaled by the core). */
export function useTreasurySetVat() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: TreasuryVatRequest) => rpc<null>({ cmd: 'treasurySetVat', args }),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}
