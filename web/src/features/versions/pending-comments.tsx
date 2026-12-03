import { MessageSquarePlus } from 'lucide-react';
import type { VersionState } from '@/backend/generated/VersionState';
import { Button } from '@/components/ui/button';
import type { CommentCell } from '@/features/comments/comments-panel';
import { formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useAccess } from '@/project/use-project';
import { usePendingComments } from './use-workflow';
import type { Labels } from './version-detail';

/** Accounts above their threshold that still need a comment (EX-A04). */
export function PendingComments({
  state,
  entity,
  labels,
  onComment,
}: {
  state: VersionState;
  entity: string;
  labels: Labels;
  onComment: (cell: CommentCell) => void;
}) {
  const { t, locale } = useCodeT();
  const pending = usePendingComments(state.version.code, entity);
  const canComment = useAccess('COMMENT');
  if (!pending.data) return null;
  const p = pending.data;
  if (!p.reference) return <p className="text-small text-text-2">{t('workflow.noReference')}</p>;
  if (p.accounts.length === 0) {
    return (
      <p className="text-small text-positive-text" data-testid="pending-none">
        {t('workflow.pending.none')}
      </p>
    );
  }
  return (
    <div className="rounded-md border border-warning/40 bg-warning/8 p-4" data-testid="pending-comments">
      <h3 className="text-h3 font-semibold text-text">{t('workflow.pending.title')}</h3>
      <p className="mt-1 text-small text-text-2">
        {t('workflow.pending.body', {
          from: formatPeriod(p.from, locale, 'short'),
          to: formatPeriod(p.to, locale, 'short'),
          reference: p.reference,
        })}
      </p>
      <ul className="mt-3 flex flex-col divide-y divide-border">
        {p.accounts.map((a) => (
          <li key={a} className="flex items-center justify-between gap-3 py-2">
            <span className="text-body text-text">{labels.account(a)}</span>
            {canComment === 'ALL' || canComment === 'OWN_SCOPE' ? (
              <Button
                variant="secondary"
                size="sm"
                data-testid={`pending-comment-${a}`}
                onClick={() =>
                  onComment({
                    version: state.version.code,
                    entity,
                    account: a,
                    accountLabel: labels.account(a),
                    entityLabel: labels.entity(entity),
                  })
                }
              >
                <MessageSquarePlus aria-hidden="true" />
                {t('workflow.pending.comment')}
              </Button>
            ) : null}
          </li>
        ))}
      </ul>
    </div>
  );
}
