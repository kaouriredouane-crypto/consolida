import { useQuery } from '@tanstack/react-query';
import { getBackend } from '@/backend';

export function useAppInfo() {
  return useQuery({
    queryKey: ['app-info'],
    queryFn: async () => (await getBackend()).appInfo(),
  });
}

export function useBackendKind() {
  return useQuery({
    queryKey: ['backend-kind'],
    queryFn: async () => (await getBackend()).kind,
  });
}

/** Demo allocation: 1,000,000.00 MAD of head-office costs split by FTE. */
export const DEMO_ALLOCATION = {
  totalCents: 100_000_000,
  rows: [
    { key: 'medicine', weight: '12.5' },
    { key: 'engineering', weight: '7' },
    { key: 'architecture', weight: '3.5' },
  ],
} as const;

export function useDemoAllocation() {
  return useQuery({
    queryKey: ['demo-allocation', DEMO_ALLOCATION.totalCents],
    queryFn: async () =>
      (await getBackend()).allocate(
        DEMO_ALLOCATION.totalCents,
        DEMO_ALLOCATION.rows.map((r) => r.weight),
      ),
  });
}
