import type { BalanceRequest } from '@/backend/generated/BalanceRequest';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import type { DrillTarget } from './balance-table';
import { SourcesTable } from './sources-table';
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
        <SourcesTable lines={lines} caption={title} testId="bal-drill" />
      )}
    </SidePanel>
  );
}
