import { MessageSquareQuote } from 'lucide-react';
import type { Comment } from '@/backend/generated/Comment';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { useCodeT } from '@/lib/i18n-helpers';

/** At most 3 key messages: comments flagged « message clé » (EX-A05). */
export function KeyMessages({ comments, labels }: { comments: Comment[]; labels: Labels }) {
  const { t } = useCodeT();
  const messages = comments
    .filter((c) => c.keyMessage && c.parent === null)
    .sort((a, b) => b.createdAt.localeCompare(a.createdAt))
    .slice(0, 3);
  return (
    <Card aria-labelledby="key-messages" className="h-full">
      <CardHeader
        titleId="key-messages"
        title={t('summary.keyMessages')}
        subtitle={t('summary.keyMessagesHint')}
      />
      <CardBody>
        {messages.length === 0 ? (
          <p className="text-small text-text-2" data-testid="key-messages-empty">
            {t('summary.keyMessagesEmpty')}
          </p>
        ) : (
          <ol className="flex flex-col gap-4" data-testid="key-messages">
            {messages.map((m, i) => (
              <li key={m.id} className="flex gap-3">
                <span
                  aria-hidden="true"
                  className="grid size-7 shrink-0 place-items-center rounded-full bg-accent-soft text-caption font-semibold text-accent tabular"
                >
                  {i + 1}
                </span>
                <div className="min-w-0">
                  <p className="text-body text-pretty text-text">{m.body}</p>
                  <p className="mt-1 flex items-center gap-1.5 text-caption text-text-3">
                    <MessageSquareQuote className="size-3.5" aria-hidden="true" />
                    {m.authorName} · {labels.entity(m.entity)} · {labels.account(m.account)}
                  </p>
                </div>
              </li>
            ))}
          </ol>
        )}
      </CardBody>
    </Card>
  );
}
