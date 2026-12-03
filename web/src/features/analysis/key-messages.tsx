import { Star } from 'lucide-react';
import type { Comment } from '@/backend/generated/Comment';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { useCodeT } from '@/lib/i18n-helpers';

/** Comments flagged as key messages for the management (EX-A05). */
export function KeyMessages({
  comments,
  version,
  labels,
}: {
  comments: Comment[];
  version: string;
  labels: Labels;
}) {
  const { t } = useCodeT();
  const keys = comments.filter((c) => c.version === version && c.keyMessage && c.parent === null);
  return (
    <section
      aria-labelledby="key-messages-title"
      className="self-start rounded-md border border-border bg-surface p-5 shadow-card"
      data-testid="key-messages"
    >
      <h2 id="key-messages-title" className="flex items-center gap-2 text-h3 font-semibold text-text">
        <Star className="size-4 text-accent" aria-hidden="true" />
        {t('analysis.keyMessages.title')}
      </h2>
      {keys.length === 0 ? (
        <p className="mt-2 text-small text-text-2">{t('analysis.keyMessages.empty')}</p>
      ) : (
        <ul className="mt-3 flex flex-col divide-y divide-border">
          {keys.map((c) => (
            <li key={c.id} className="py-3">
              <p className="text-caption font-medium text-text-3">
                {labels.entity(c.entity)} · {labels.account(c.account)}
              </p>
              <p className="mt-1 whitespace-pre-wrap break-words text-body text-text">{c.body}</p>
              <p className="mt-1 text-caption text-text-3">{c.authorName}</p>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
