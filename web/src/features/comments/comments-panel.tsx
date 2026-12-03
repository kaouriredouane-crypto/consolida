import { CheckCircle2, MessageSquareReply, RotateCcw, Star } from 'lucide-react';
import { useState } from 'react';
import type { Comment } from '@/backend/generated/Comment';
import { Button } from '@/components/ui/button';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useAccess } from '@/project/use-project';
import { threadsOf, useAddComment, useComments, useKeyMessage, useResolveComment } from './use-comments';

/** The cell being commented, with its display labels. */
export interface CommentCell {
  version: string;
  entity: string;
  account: string;
  accountLabel: string;
  entityLabel: string;
}

const MAX = 2000;

function Composer({
  cell,
  parent,
  allowKey,
  placeholder,
  testId,
}: {
  cell: CommentCell;
  parent: number | null;
  allowKey: boolean;
  placeholder: string;
  testId: string;
}) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const add = useAddComment();
  const [body, setBody] = useState('');
  const [key, setKey] = useState(false);
  const id = `${testId}-body`;
  const submit = () =>
    add.mutate(
      {
        version: cell.version,
        entity: cell.entity,
        bu: null,
        account: cell.account,
        period: null,
        parent,
        body,
        keyMessage: key,
      },
      {
        onSuccess: () => {
          setBody('');
          setKey(false);
          push({ text: tc('comments.added') });
        },
      },
    );
  return (
    <div className="flex flex-col gap-2">
      <label htmlFor={id} className="sr-only">
        {parent === null ? t('comments.body') : t('comments.reply')}
      </label>
      <textarea
        id={id}
        rows={parent === null ? 4 : 2}
        maxLength={MAX}
        value={body}
        onChange={(e) => setBody(e.target.value)}
        placeholder={placeholder}
        className="w-full rounded-sm border border-border bg-surface px-3 py-2 text-body placeholder:text-text-3 focus-visible:border-accent"
        data-testid={id}
      />
      <div className="flex flex-wrap items-center justify-between gap-2">
        {allowKey ? (
          <label className="inline-flex items-center gap-2 text-small text-text-2">
            <input
              type="checkbox"
              checked={key}
              onChange={(e) => setKey(e.target.checked)}
              className="size-4 accent-[var(--accent)]"
              data-testid={`${testId}-key`}
            />
            {t('comments.keyMessage')}
          </label>
        ) : (
          <span className="text-caption text-text-3">{t('comments.count', { count: body.length })}</span>
        )}
        <Button
          size="sm"
          disabled={!body.trim() || add.isPending}
          onClick={submit}
          data-testid={`${testId}-submit`}
        >
          {parent === null ? t('comments.add') : t('comments.reply')}
        </Button>
      </div>
      {add.error ? (
        <p role="alert" className="text-small text-negative">
          {errorMessage(t, add.error)}
        </p>
      ) : null}
    </div>
  );
}

function Message({ c, locale }: { c: Comment; locale: string }) {
  const date = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }).format(
    new Date(c.createdAt),
  );
  return (
    <div>
      <p className="text-small">
        <span className="font-semibold text-text">{c.authorName}</span>
        <span className="text-text-3"> · {date}</span>
      </p>
      <p className="mt-1 whitespace-pre-wrap break-words text-body text-text">{c.body}</p>
    </div>
  );
}

/** Threads of comments on an account × entity × version (EX-A04). */
export function CommentsPanel({ cell, onClose }: { cell: CommentCell | null; onClose: () => void }) {
  const { t, locale } = useCodeT();
  const access = useAccess('COMMENT');
  const comments = useComments(cell?.version ?? null);
  const resolve = useResolveComment();
  const keyMessage = useKeyMessage();
  const manage = access === 'ALL' || access === 'OWN_SCOPE';
  const threads = cell && comments.data ? threadsOf(comments.data, cell) : [];
  return (
    <SidePanel
      open={cell !== null}
      onOpenChange={(o) => !o && onClose()}
      title={t('comments.title')}
      description={
        cell
          ? t('comments.context', {
              account: cell.accountLabel,
              entity: cell.entityLabel,
              version: cell.version,
            })
          : undefined
      }
    >
      {cell ? (
        <div className="flex flex-col gap-5" data-testid="comments-panel">
          {comments.isPending ? (
            <Skeleton className="h-24 w-full" />
          ) : threads.length === 0 ? (
            <p className="text-small text-text-2">{t('comments.empty')}</p>
          ) : (
            <ol className="flex flex-col gap-4">
              {threads.map(({ root, replies }) => (
                <li
                  key={root.id}
                  className="rounded-md border border-border bg-surface p-4"
                  data-testid={`comment-${root.id}`}
                >
                  <div className="mb-2 flex flex-wrap gap-1.5">
                    {root.keyMessage ? <StatusChip tone="accent">{t('comments.keyBadge')}</StatusChip> : null}
                    {root.status === 'RESOLVED' ? (
                      <StatusChip tone="positive">{t('comments.resolved')}</StatusChip>
                    ) : null}
                  </div>
                  <Message c={root} locale={locale} />
                  {replies.length > 0 ? (
                    <ol className="mt-3 flex flex-col gap-3 border-s-2 border-border ps-3">
                      {replies.map((r) => (
                        <li key={r.id}>
                          <Message c={r} locale={locale} />
                        </li>
                      ))}
                    </ol>
                  ) : null}
                  {manage ? (
                    <div className="mt-3 flex flex-wrap gap-1">
                      <Button
                        variant="ghost"
                        size="sm"
                        onClick={() => resolve.mutate({ id: root.id, resolved: root.status !== 'RESOLVED' })}
                      >
                        {root.status === 'RESOLVED' ? (
                          <RotateCcw aria-hidden="true" />
                        ) : (
                          <CheckCircle2 aria-hidden="true" />
                        )}
                        {root.status === 'RESOLVED' ? t('comments.reopen') : t('comments.resolve')}
                      </Button>
                      <Button
                        variant="ghost"
                        size="sm"
                        onClick={() => keyMessage.mutate({ id: root.id, keyMessage: !root.keyMessage })}
                        data-testid={`comment-${root.id}-key`}
                      >
                        <Star aria-hidden="true" />
                        {root.keyMessage ? t('comments.unsetKey') : t('comments.setKey')}
                      </Button>
                    </div>
                  ) : null}
                  {access !== 'DENIED' ? (
                    <details className="mt-3 group">
                      <summary className="inline-flex cursor-pointer items-center gap-1.5 rounded-xs text-small font-medium text-accent focus-visible:outline-2 focus-visible:outline-accent">
                        <MessageSquareReply className="size-4" aria-hidden="true" />
                        {t('comments.reply')}
                      </summary>
                      <div className="mt-2">
                        <Composer
                          cell={cell}
                          parent={root.id}
                          allowKey={false}
                          placeholder={t('comments.replyPlaceholder')}
                          testId={`comment-${root.id}-reply`}
                        />
                      </div>
                    </details>
                  ) : null}
                </li>
              ))}
            </ol>
          )}
          {manage ? (
            <div className="border-t border-border pt-4">
              <Composer
                cell={cell}
                parent={null}
                allowKey
                placeholder={t('comments.placeholder')}
                testId="comment-new"
              />
            </div>
          ) : (
            <p className="rounded-md bg-surface-2 px-3 py-2 text-small text-text-2">
              {access === 'READ_AND_REPLY' ? t('comments.replyOnly') : t('comments.readOnly')}
            </p>
          )}
        </div>
      ) : null}
    </SidePanel>
  );
}
