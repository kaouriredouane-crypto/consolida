import { Undo2 } from 'lucide-react';
import type { ImportBatch } from '@/backend/generated/ImportBatch';
import { Button } from '@/components/ui/button';
import { StatusChip } from '@/components/ui/status-chip';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  items: ImportBatch[];
  canEdit: boolean;
  pending: boolean;
  onCancel: (batch: ImportBatch) => void;
}

/** History of the publications: each one can be cancelled (EX-I14). */
export function PublicationsList({ items, canEdit, pending, onCancel }: Props) {
  const { t, locale } = useCodeT();
  if (items.length === 0)
    return (
      <p className="text-small text-text-3" data-testid="gateway-publications-empty">
        {t('pedagogy.bridge.noPublication')}
      </p>
    );
  const when = (iso: string) => {
    const d = new Date(iso);
    return Number.isNaN(d.getTime())
      ? iso
      : new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }).format(d);
  };
  return (
    <ul className="flex flex-col divide-y divide-border" data-testid="gateway-publications">
      {items.map((b) => {
        const active = b.status === 'ACTIVE';
        const where = b.summary.entities.map((e) => `${e}/${b.summary.bus.join(', ')}`).join(', ');
        const scope = [b.summary.versions.join(', '), where].filter(Boolean).join(' · ');
        return (
          <li
            key={b.id}
            className="flex flex-wrap items-center justify-between gap-3 py-3"
            data-status={b.status}
          >
            <div className="min-w-0">
              <p className="flex items-center gap-2 text-small font-medium text-text">
                #{b.id} · {scope}
                <StatusChip tone={active ? 'positive' : 'neutral'}>
                  {active ? t('pedagogy.bridge.active') : t('pedagogy.bridge.cancelled')}
                </StatusChip>
              </p>
              <p className="text-caption text-text-3">
                {t('pedagogy.bridge.publishedBy', {
                  date: when(b.createdAt),
                  author: b.createdBy,
                  count: b.facts,
                })}
              </p>
            </div>
            {active && canEdit ? (
              <Button
                variant="secondary"
                size="sm"
                disabled={pending}
                onClick={() => onCancel(b)}
                data-testid={`gateway-cancel-${b.id}`}
              >
                <Undo2 aria-hidden="true" />
                {t('pedagogy.bridge.cancel')}
              </Button>
            ) : null}
          </li>
        );
      })}
    </ul>
  );
}
