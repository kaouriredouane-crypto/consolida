import type { IfrsStatementsView } from '@/backend/generated/IfrsStatementsView';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { EmptyState } from '@/components/ui/empty-state';
import { useCodeT } from '@/lib/i18n-helpers';
import { DividendsCard } from './dividends-card';
import { EquityTable } from './equity-table';
import { IfrsStatementTable } from './ifrs-statement-table';

type Props = { view: IfrsStatementsView; currency: string };

/** Statement of changes in equity (IAS 1 §106) and the dividends entered. */
export function EquityTab({ view, currency }: Props) {
  const { t } = useCodeT();
  return (
    <div className="flex flex-col gap-6">
      {view.equity.length === 0 ? (
        <div data-testid="is-equity-empty">
          <EmptyState title={t('ifrsStatements.equity.title')} body={t('ifrsStatements.equity.none')} />
        </div>
      ) : (
        <Card>
          <CardHeader
            title={t('ifrsStatements.equity.title')}
            subtitle={t('ifrsStatements.equity.subtitle', {
              previous: view.compareSheetPeriod ?? '—',
              period: view.period ?? '—',
              currency,
            })}
          />
          <CardBody className="flex flex-col gap-3">
            <EquityTable rows={view.equity} caption={t('ifrsStatements.equity.title')} />
            <p className="text-caption text-text-3">{t('ifrsStatements.equity.note')}</p>
          </CardBody>
        </Card>
      )}
      <DividendsCard view={view} />
    </div>
  );
}

/** Statement of cash flows, indirect method (IAS 7 §18 b). */
export function FlowsTab({ view, currency }: Props) {
  const { t } = useCodeT();
  if (view.cashFlows.length === 0)
    return (
      <div data-testid="is-flows-empty">
        <EmptyState title={t('ifrsStatements.flows.title')} body={t('ifrsStatements.flows.none')} />
      </div>
    );
  return (
    <Card>
      <CardHeader
        title={t('ifrsStatements.flows.title')}
        subtitle={t('ifrsStatements.flows.subtitle', { period: view.period ?? '—', currency })}
      />
      <CardBody className="flex flex-col gap-3">
        <IfrsStatementTable
          id="FLOWS"
          rows={view.cashFlows}
          caption={t('ifrsStatements.flows.title')}
          single
        />
        <p className="text-caption text-text-3">{t('ifrsStatements.flows.note')}</p>
      </CardBody>
    </Card>
  );
}
