import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { DuplicateRequest } from '@/backend/generated/DuplicateRequest';
import type { PendingComments } from '@/backend/generated/PendingComments';
import type { StatusRequest } from '@/backend/generated/StatusRequest';
import type { VersionState } from '@/backend/generated/VersionState';
import { useToasts } from '@/components/ui/toast';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

const OVERVIEW_KEY = ['versions-overview'] as const;

/** Statuses of the workflow, in order (Rust `workflow::*`). */
export const STATUSES = ['BROUILLON', 'SOUMIS', 'VALIDE', 'VERROUILLE'] as const;

export function statusTone(status: string) {
  switch (status) {
    case 'SOUMIS':
      return 'warning' as const;
    case 'VALIDE':
      return 'positive' as const;
    case 'VERROUILLE':
      return 'locked' as const;
    default:
      return 'neutral' as const;
  }
}

/** Versions with their status by entity of the user's scope. */
export function useVersionsOverview() {
  return useQuery({
    queryKey: OVERVIEW_KEY,
    queryFn: () => rpc<VersionState[]>({ cmd: 'versionsOverview' }),
  });
}

/** Accounts that still need a comment before the entity is validated. */
export function usePendingComments(version: string | null, entity: string | null) {
  return useQuery({
    queryKey: ['pending-comments', version, entity],
    queryFn: () =>
      rpc<PendingComments>({
        cmd: 'pendingComments',
        args: { version: version ?? '', entity: entity ?? '' },
      }),
    enabled: version !== null && entity !== null,
  });
}

/** Runs a workflow command, refreshes what depends on it and confirms. */
function useWorkflowMutation<V>(run: (vars: V) => Promise<VersionState>, toast: (vars: V) => string) {
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  const { tc } = useCodeT();
  return useMutation({
    mutationFn: run,
    onSuccess: (_state, vars) => {
      // The settings hold the statuses and the lock; the data may change too.
      void client.invalidateQueries({
        predicate: (q) => q.queryKey[0] !== 'project-status' && q.queryKey[0] !== 'demo-snapshot',
      });
      push({ text: tc(toast(vars)) });
    },
  });
}

export function useSetStatus() {
  return useWorkflowMutation(
    (args: StatusRequest) => rpc<VersionState>({ cmd: 'setEntityStatus', args }),
    (args) => `workflow.done.${args.action}`,
  );
}

export function useLockVersion() {
  return useWorkflowMutation(
    (code: string) => rpc<VersionState>({ cmd: 'lockVersion', args: { code } }),
    () => 'workflow.done.lock',
  );
}

export function useUnlockVersion() {
  return useWorkflowMutation(
    (args: { code: string; reason: string }) => rpc<VersionState>({ cmd: 'unlockVersion', args }),
    () => 'workflow.done.unlock',
  );
}

export function useDuplicateVersion() {
  return useWorkflowMutation(
    (args: DuplicateRequest) => rpc<VersionState>({ cmd: 'duplicateVersion', args }),
    () => 'workflow.done.duplicate',
  );
}
