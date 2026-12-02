import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { getBackend } from '@/backend';
import type { ProjectStatus, Request } from '@/backend';
import type { Access } from '@/backend/generated/Access';
import type { Permission } from '@/backend/generated/Permission';
import type { StructureView } from '@/backend/generated/StructureView';

export const STATUS_KEY = ['project-status'] as const;

/** Current project state: none, locked or open (with the session). */
export function useProjectStatus() {
  return useQuery({
    queryKey: STATUS_KEY,
    queryFn: async () => (await getBackend()).rpc<ProjectStatus>({ cmd: 'status' }),
    staleTime: Infinity,
  });
}

export async function rpc<T>(request: Request): Promise<T> {
  return (await getBackend()).rpc<T>(request);
}

/**
 * Runs a request that returns the project status, and stores it. Other
 * project queries are refreshed (the session or the project changed).
 */
export function useStatusMutation<V>(run: (vars: V) => Promise<ProjectStatus>) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: (status) => {
      client.setQueryData(STATUS_KEY, status);
      void client.invalidateQueries({
        predicate: (q) => q.queryKey[0] !== STATUS_KEY[0] && q.queryKey[0] !== 'demo-snapshot',
      });
    },
  });
}

/** Access of the current user to a permission (PRD §13.1, from Rust). */
export function useAccess(permission: Permission): Access {
  const status = useProjectStatus().data;
  return status?.session?.grants.find((g) => g.permission === permission)?.access ?? 'DENIED';
}

export function useCan(permission: Permission): boolean {
  return useAccess(permission) !== 'DENIED';
}

/** Entities and BUs visible to the user (scope applied by the core). */
export function useStructure() {
  return useQuery({ queryKey: ['structure'], queryFn: () => rpc<StructureView>({ cmd: 'structure' }) });
}
