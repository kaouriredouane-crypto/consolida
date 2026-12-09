import type { TreasuryRequest } from '@/backend/generated/TreasuryRequest';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { SourcesTable } from '@/features/balance/sources-table';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import type { TreasuryTarget } from './amounts-card';
import { useTreasuryDrill } from './use-treasury';

/** Source lines of a treasury amount, before eliminations. */
export function TreasuryDrill(props: {
  request: TreasuryRequest;
  version: string;
  period: string;
  target: TreasuryTarget | null;
  onClose: () => void;
}) {
  const { t } = useCodeT();
  const { target } = props;
  const drill = useTreasuryDrill(
    target ? { request: props.request, key: target.key, entity: target.entity } : null,
  );
  const lines = drill.data ?? [];
  return (
    <SidePanel
      open={target !== null}
      onOpenChange={(open) => (open ? null : props.onClose())}
      title={target?.label ?? ''}
      description={t('statements.drill.subtitle', { version: props.version, period: props.period })}
    >
      {drill.isError ? (
        <ErrorState onRetry={() => void drill.refetch()} message={errorMessage(t, drill.error)} />
      ) : drill.isLoading ? (
        <Skeleton className="h-48 w-full" />
      ) : lines.length === 0 ? (
        <EmptyState title={t('balance.drill.emptyTitle')} body={t('balance.drill.emptyBody')} />
      ) : (
        <SourcesTable lines={lines} caption={target?.label ?? ''} testId="tr-drill" />
      )}
    </SidePanel>
  );
}
