import type { EntryLine } from '@/backend/generated/EntryLine';
import { SidePanel } from '@/components/ui/side-panel';
import { money } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

interface Props {
  /** `null`: closed. */
  entry: { title: string; lines: EntryLine[] } | null;
  onClose: () => void;
}

/** The entry a document or a receipt would be booked with (proposed, never booked by Consolida). */
export function EntryPanel({ entry, onClose }: Props) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const debit = entry?.lines.reduce((s, l) => s + l.debit, 0) ?? 0;
  const credit = entry?.lines.reduce((s, l) => s + l.credit, 0) ?? 0;
  return (
    <SidePanel
      open={entry !== null}
      onOpenChange={(o) => (o ? undefined : onClose())}
      title={entry?.title ?? ''}
      description={t('billing.entry.description')}
    >
      <table className="w-full text-small" data-testid="bl-entry">
        <caption className="sr-only">{entry?.title}</caption>
        <thead className="text-caption text-text-3">
          <tr>
            <th scope="col" className="py-2 text-start font-medium">
              {t('billing.entry.account')}
            </th>
            <th scope="col" className="py-2 text-end font-medium">
              {t('billing.entry.debit')}
            </th>
            <th scope="col" className="py-2 text-end font-medium">
              {t('billing.entry.credit')}
            </th>
          </tr>
        </thead>
        <tbody>
          {entry?.lines.map((l) => (
            <tr key={`${l.account}-${l.debit}-${l.credit}`} className="border-t border-border">
              <th scope="row" className="py-2 text-start font-mono font-normal">
                {l.account}
              </th>
              <td className="py-2 text-end tabular">{money(l.debit, unit)}</td>
              <td className="py-2 text-end tabular">{money(l.credit, unit)}</td>
            </tr>
          ))}
          <tr className="border-t border-rule-strong font-medium">
            <th scope="row" className="py-2 text-start">
              {t('billing.entry.total')}
            </th>
            <td className="py-2 text-end tabular">{money(debit, unit)}</td>
            <td className="py-2 text-end tabular">{money(credit, unit)}</td>
          </tr>
        </tbody>
      </table>
    </SidePanel>
  );
}
