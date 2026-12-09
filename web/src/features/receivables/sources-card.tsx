import { Trash2 } from 'lucide-react';
import type { ReceivableSource } from '@/backend/generated/ReceivableSource';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { shortDate } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { sourceKey } from './format';

/** Imported ledgers and aged balances, with their batch; deletion for the data editors. */
export function SourcesCard({
  sources,
  onDelete,
}: {
  sources: ReceivableSource[];
  onDelete: (s: ReceivableSource) => void;
}) {
  const { t, tc } = useCodeT();
  const period = (s: ReceivableSource) =>
    s.kind === 'AGED' ? shortDate(s.date) : `${shortDate(s.from)} → ${shortDate(s.to)}`;
  return (
    <ChartFrame
      title={t('receivables.sources.title')}
      subtitle={t('receivables.sources.subtitle')}
      source={t('receivables.sources.source')}
      figure={t('receivables.figure', { n: 6 })}
      titleId="rc-sources-title"
    >
      {sources.length === 0 ? (
        <p className="text-small text-text-3" data-testid="rc-sources-empty">
          {t('receivables.sources.empty')}
        </p>
      ) : (
        <div
          tabIndex={0}
          className="scroll-region max-h-80 overflow-auto rounded-md border border-border bg-surface"
        >
          <table className="w-full text-small" data-testid="rc-sources">
            <caption className="sr-only">{t('receivables.sources.title')}</caption>
            <thead className="sticky top-0 z-10 bg-surface text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('receivables.aging.entity')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('receivables.sources.kind')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('receivables.sources.dates')}
                </th>
                <th scope="col" className="px-3 py-2 text-end font-medium">
                  {t('receivables.sources.lines')}
                </th>
                <th scope="col" className="px-3 py-2 text-end font-medium">
                  {t('receivables.sources.batch')}
                </th>
                <th scope="col" className="px-3 py-2">
                  <span className="sr-only">{t('receivables.sources.actions')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {sources.map((s) => {
                const id = `${s.entity}-${s.kind}-${s.date ?? 'ledger'}`;
                return (
                  <tr key={id} className="border-t border-border" data-testid={`rc-source-${id}`}>
                    <th scope="row" className="px-3 py-2 text-start font-medium">
                      {s.entity}
                    </th>
                    <td className="px-3 py-2">{tc(sourceKey(s.kind))}</td>
                    <td className="px-3 py-2 tabular whitespace-nowrap">{period(s)}</td>
                    <td className="px-3 py-2 text-end tabular">{s.lines}</td>
                    <td className="px-3 py-2 text-end font-mono text-caption text-text-3">
                      #{String(s.batch)}
                    </td>
                    <td className="px-3 py-1 text-end">
                      {s.canEdit ? (
                        <Button
                          variant="ghost"
                          size="icon"
                          className="size-8"
                          aria-label={t('receivables.sources.delete', { entity: s.entity, dates: period(s) })}
                          data-testid={`rc-delete-${id}`}
                          onClick={() => onDelete(s)}
                        >
                          <Trash2 aria-hidden="true" />
                        </Button>
                      ) : null}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </ChartFrame>
  );
}
