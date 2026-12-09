import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { ParticipationKey } from '@/backend/generated/ParticipationKey';
import type { ParticipationSaveRequest } from '@/backend/generated/ParticipationSaveRequest';
import type { StatementsRequest } from '@/backend/generated/StatementsRequest';
import type { StatutoryView } from '@/backend/generated/StatutoryView';
import { rpc } from '@/project/use-project';

const KEY = 'statutory';

/** Statutory consolidated statements N / N-1, perimeter and journal (computed by the core). */
export function useStatutory(req: StatementsRequest | null) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<StatutoryView>({ cmd: 'statutory', args: req as StatementsRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
    retry: false,
  });
}

/** Adds or replaces a holding link (checked and journaled by the core). */
export function useParticipationSave() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: ParticipationSaveRequest) => rpc<null>({ cmd: 'participationSave', args }),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}

/** Deletes a holding link (journaled by the core). */
export function useParticipationDelete() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: ParticipationKey) => rpc<null>({ cmd: 'participationDelete', args }),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}
