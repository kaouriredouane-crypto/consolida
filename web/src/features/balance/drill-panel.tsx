import type { BalanceRequest } from '@/backend/generated/BalanceRequest';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { errorMessage } from '@/lib/errors';
import { formatCents } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import type { DrillTarget } from './balance-table';
import { useBalanceDrill } from './use-balance';

/** Source lines of a cell: batch, row of the file, original amount. */
export function DrillPanel(props: {
  request: BalanceRequest;
  target: DrillTarget | null;
  onClose: () => void;
}) {
  const { t } = useCodeT();
  const { target } = props;
  const drill = useBalanceDrill(
    target ? { request: props.request, kind: target.kind, code: target.code, entity: target.entity } : null,
  );
  const lines = drill.data ?? [];
  const title = target ? `${target.code} ${target.label}`.trim() : '';
  return (
    <SidePanel
      open={target !== null}
      onOpenChange={(open) => (open ? null : props.onClose())}
      title={title}
      description={t('balance.drill.subtitle', { entity: target?.entity ?? t('balance.drill.allEntities') })}
    >
      {drill.isError ? (
        <ErrorState onRetry={() => void drill.refetch()} message={errorMessage(t, drill.error)} />
      ) : drill.isLoading ? (
        <Skeleton className="h-48 w-full" />
      ) : lines.length === 0 ? (
        <EmptyState title={t('balance.drill.emptyTitle')} body={t('balance.drill.emptyBody')} />
      ) : (
        <table className="w-full text-small" data-testid="bal-drill">
          <caption className="sr-only">{title}</caption>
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
      )}
    </SidePanel>
  );
}
