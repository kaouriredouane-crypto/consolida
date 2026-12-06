import { Link } from '@tanstack/react-router';
import { ArrowRight, MessageSquareQuote } from 'lucide-react';
import type { Comment } from '@/backend/generated/Comment';
import { Button } from '@/components/ui/button';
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
    <Card aria-labelledby="key-messages" className="flex h-full flex-col">
      <CardHeader
        titleId="key-messages"
        title={t('summary.keyMessages')}
        subtitle={t('summary.keyMessagesHint')}
      />
      <CardBody className="flex flex-1 flex-col">
        {messages.length === 0 ? (
          <div
            className="flex flex-1 flex-col items-center justify-center gap-3 rounded-md border border-dashed border-border px-6 py-8 text-center"
            data-testid="key-messages-empty"
          >
            <span
              aria-hidden="true"
              className="grid size-10 place-items-center rounded-full bg-accent-soft text-accent"
            >
              <MessageSquareQuote className="size-5" />
            </span>
            <p className="text-body font-medium text-text">{t('summary.keyMessagesEmptyTitle')}</p>
            <p className="max-w-xs text-small text-pretty text-text-2">{t('summary.keyMessagesEmpty')}</p>
            <Button variant="secondary" size="sm" asChild>
              <Link to="/analysis" search={(s) => s}>
                {t('summary.keyMessagesEmptyAction')}
                <ArrowRight aria-hidden="true" />
              </Link>
            </Button>
          </div>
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
