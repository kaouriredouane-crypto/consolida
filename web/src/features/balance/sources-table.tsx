import type { BalanceSource } from '@/backend/generated/BalanceSource';
import { formatCents } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/** Source lines of an amount: batch, row of the file, original amount. */
export function SourcesTable(props: { lines: BalanceSource[]; caption: string; testId: string }) {
  const { t } = useCodeT();
  const { lines, caption, testId } = props;
  return (
    <table className="w-full text-small" data-testid={testId}>
      <caption className="sr-only">{caption}</caption>
      <thead className="text-caption text-text-3">
        <tr>
          <th scope="col" className="py-2 pe-2 text-start font-medium">
            {t('balance.drill.source')}
          </th>
          <th scope="col" className="py-2 pe-2 text-start font-medium">
            {t('balance.drill.trace')}
          </th>
          <th scope="col" className="py-2 text-end font-medium">
            {t('balance.drill.amount')}
          </th>
        </tr>
      </thead>
      <tbody>
        {lines.map((l) => (
          <tr key={`${l.batch}-${l.row}-${l.sourceCode}`} className="border-t border-border align-top">
            <th scope="row" className="py-2 pe-2 text-start font-normal">
              <span className="tabular text-text-3">{l.sourceCode}</span> {l.sourceLabel}
              <span className="block text-caption text-text-3">
                {l.entity} · {l.period}
                {l.partner ? ` · ${t('balance.drill.partner', { partner: l.partner })}` : ''}
              </span>
            </th>
            <td className="py-2 pe-2 text-caption text-text-2">
              {t('balance.drill.batchRow', { batch: l.batch, row: l.row })}
            </td>
            <td className="py-2 text-end tabular">
              {formatCents(l.cents, { decimals: false })}
              {l.cents !== l.originalCents ? (
                <span className="block text-caption text-text-3">
                  {formatCents(l.originalCents, { decimals: false })}
                </span>
              ) : null}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
