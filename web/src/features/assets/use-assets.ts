import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { AssetPlanRequest } from '@/backend/generated/AssetPlanRequest';
import type { AssetPlanView } from '@/backend/generated/AssetPlanView';
import type { AssetSaveRequest } from '@/backend/generated/AssetSaveRequest';
import type { AssetsRequest } from '@/backend/generated/AssetsRequest';
import type { AssetsView } from '@/backend/generated/AssetsView';
import { rpc } from '@/project/use-project';

const KEY = 'assets';

/** Table of fixed assets and its reconciliation with the balance (computed by the core). */
export function useAssets(req: AssetsRequest | null) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<AssetsView>({ cmd: 'assets', args: req as AssetsRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

/** Depreciation plan of one asset, year by year. */
export function useAssetPlan(req: AssetPlanRequest | null) {
  return useQuery({
    queryKey: [KEY, 'plan', req],
    queryFn: () => rpc<AssetPlanView>({ cmd: 'assetPlan', args: req as AssetPlanRequest }),
    enabled: req !== null,
  });
}

/** Creates or edits an asset of the register (journaled by the core). */
export function useAssetSave() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: AssetSaveRequest) => rpc<null>({ cmd: 'assetSave', args }),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}

/** Deletes an asset of the register (journaled by the core). */
export function useAssetDelete() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: AssetPlanRequest) => rpc<null>({ cmd: 'assetDelete', args }),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}
