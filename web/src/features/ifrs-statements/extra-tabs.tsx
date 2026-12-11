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
      {view.equity.length > 0 ? <PreviousEquity view={view} /> : null}
      <DividendsCard view={view} />
    </div>
  );
}

/** The statement of changes in equity of the comparative year (IAS 1 §38), or why it is missing. */
function PreviousEquity({ view }: { view: IfrsStatementsView }) {
  const { t } = useCodeT();
  if (view.equityPrevious.length === 0)
    return (
      <p className="text-caption text-text-3" data-testid="is-equity-previous-none">
        {t('ifrsStatements.equity.noPrevious')}
      </p>
    );
  return (
    <Card>
      <CardHeader
        title={t('ifrsStatements.equity.previousTitle')}
        subtitle={t('ifrsStatements.equity.previousSubtitle', { period: view.compareSheetPeriod ?? '—' })}
      />
      <CardBody>
        <EquityTable
          id="EQUITY_PREVIOUS"
          rows={view.equityPrevious}
          caption={t('ifrsStatements.equity.previousTitle')}
        />
      </CardBody>
    </Card>
  );
}

/** Statement of cash flows, indirect method (IAS 7 §18 b), with the comparative year when known. */
export function FlowsTab({ view, currency }: Props) {
  const { t } = useCodeT();
  const hasPrevious = view.cashFlows.some((r) => r.previous !== null);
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
          single={!hasPrevious}
        />
        <p className="text-caption text-text-3">{t('ifrsStatements.flows.note')}</p>
        {hasPrevious ? null : (
          <p className="text-caption text-text-3" data-testid="is-flows-previous-none">
            {t('ifrsStatements.flows.noPrevious')}
          </p>
        )}
      </CardBody>
    </Card>
  );
}
