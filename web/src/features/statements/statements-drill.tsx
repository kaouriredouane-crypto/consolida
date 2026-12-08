import type { StatementsRequest } from '@/backend/generated/StatementsRequest';
import type { StatementsView } from '@/backend/generated/StatementsView';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { SourcesTable } from '@/features/balance/sources-table';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import type { StatementTarget } from './statement-table';
import { useStatementsDrill } from './use-statements';

/** Source lines of an amount of the statements, before eliminations. */
export function StatementsDrill(props: {
  request: StatementsRequest;
  view: Pick<StatementsView, 'version' | 'period' | 'compare' | 'compareSheetPeriod' | 'compareIncomePeriod'>;
  target: StatementTarget | null;
  onClose: () => void;
}) {
  const { t } = useCodeT();
  const { target, view } = props;
  const drill = useStatementsDrill(
    target
      ? { request: props.request, statement: target.statement, key: target.key, previous: target.previous }
      : null,
  );
  const lines = drill.data ?? [];
  const period = !target?.previous
    ? view.period
    : target.statement === 'INCOME'
      ? view.compareIncomePeriod
      : view.compareSheetPeriod;
  const version = target?.previous ? view.compare : view.version;
  return (
    <SidePanel
      open={target !== null}
      onOpenChange={(open) => (open ? null : props.onClose())}
      title={target?.label ?? ''}
      description={t('statements.drill.subtitle', { version: version ?? '—', period: period ?? '—' })}
    >
      {drill.isError ? (
        <ErrorState onRetry={() => void drill.refetch()} message={errorMessage(t, drill.error)} />
      ) : drill.isLoading ? (
        <Skeleton className="h-48 w-full" />
      ) : lines.length === 0 ? (
        <EmptyState title={t('balance.drill.emptyTitle')} body={t('balance.drill.emptyBody')} />
      ) : (
        <SourcesTable lines={lines} caption={target?.label ?? ''} testId="st-drill" />
      )}
    </SidePanel>
  );
}
