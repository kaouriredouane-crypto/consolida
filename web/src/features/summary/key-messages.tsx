import { MessageSquareQuote } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import type { KeyMessage } from '@/backend/generated/KeyMessage';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import type { Lookup } from '@/demo/use-demo';
import { renderMessage } from '@/lib/messages';

/** The 3 key messages, from comments flagged « message clé » (EX-A05). */
export function KeyMessages({ messages, lookup }: { messages: KeyMessage[]; lookup: Lookup }) {
  const { t } = useTranslation();
  return (
    <Card aria-labelledby="key-messages" className="h-full">
      <CardHeader
        titleId="key-messages"
        title={t('summary.keyMessages')}
        subtitle={t('summary.keyMessagesHint')}
      />
      <CardBody>
        <ol className="flex flex-col gap-4">
          {messages.map((m, i) => (
            <li key={m.message.key} className="flex gap-3">
              <span
                aria-hidden="true"
                className="grid size-7 shrink-0 place-items-center rounded-full bg-accent-soft text-caption font-semibold text-accent tabular"
              >
                {i + 1}
              </span>
              <div className="min-w-0">
                <p className="text-body text-pretty text-text">{renderMessage(t, m.message, lookup)}</p>
                <p className="mt-1 flex items-center gap-1.5 text-caption text-text-3">
                  <MessageSquareQuote className="size-3.5" aria-hidden="true" />
                  {m.author} · {lookup.entityShort(m.entityCode)}
                </p>
              </div>
            </li>
          ))}
        </ol>
      </CardBody>
    </Card>
  );
}
