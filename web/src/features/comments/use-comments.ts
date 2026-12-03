import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { Comment } from '@/backend/generated/Comment';
import type { NewComment } from '@/backend/generated/NewComment';
import { rpc } from '@/project/use-project';

export const COMMENTS_KEY = 'comments';

/** Comments of a version visible to the user (scope applied by the core). */
export function useComments(version: string | null) {
  return useQuery({
    queryKey: [COMMENTS_KEY, version],
    queryFn: () => rpc<Comment[]>({ cmd: 'listComments', args: { version } }),
    enabled: version !== null,
  });
}

/** Refreshes the comments and what depends on them (pending accounts). */
function useRefresh() {
  const client = useQueryClient();
  return () => {
    void client.invalidateQueries({ queryKey: [COMMENTS_KEY] });
    void client.invalidateQueries({ queryKey: ['pending-comments'] });
  };
}

export function useAddComment() {
  const refresh = useRefresh();
  return useMutation({
    mutationFn: (c: NewComment) => rpc<Comment>({ cmd: 'addComment', args: c }),
    onSuccess: refresh,
  });
}

export function useResolveComment() {
  const refresh = useRefresh();
  return useMutation({
    mutationFn: (args: { id: number; resolved: boolean }) =>
      rpc<Comment>({ cmd: 'setCommentResolved', args }),
    onSuccess: refresh,
  });
}

export function useKeyMessage() {
  const refresh = useRefresh();
  return useMutation({
    mutationFn: (args: { id: number; keyMessage: boolean }) => rpc<Comment>({ cmd: 'setKeyMessage', args }),
    onSuccess: refresh,
  });
}

/** Threads of one cell: roots first (oldest first), each with its replies. */
export function threadsOf(
  comments: Comment[],
  cell: { version: string; entity: string; account: string },
): { root: Comment; replies: Comment[] }[] {
  const mine = comments.filter(
    (c) => c.version === cell.version && c.entity === cell.entity && c.account === cell.account,
  );
  return mine
    .filter((c) => c.parent === null)
    .map((root) => ({ root, replies: mine.filter((c) => c.parent === root.id) }));
}
