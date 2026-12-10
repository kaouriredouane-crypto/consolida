import type { IfrsStatementsView } from '@/backend/generated/IfrsStatementsView';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { useCodeT } from '@/lib/i18n-helpers';
import { DividendRow } from './dividend-row';

/** Dividends declared per entity (optional): otherwise deduced from the change in reserves. */
export function DividendsCard({ view }: { view: IfrsStatementsView }) {
  const { t } = useCodeT();
  if (view.dividendEntities.length === 0) return null;
  const entered = (entity: string) => view.dividends.find((d) => d.entity === entity)?.cents ?? null;
  return (
    <Card>
      <CardHeader
        title={t('ifrsStatements.dividends.title')}
        subtitle={t('ifrsStatements.dividends.subtitle')}
      />
      <CardBody className="flex flex-col gap-3">
        {view.canEdit ? null : (
          <p className="text-small text-text-2" data-testid="is-dividends-readonly">
            {t('ifrsStatements.dividends.readOnly')}
          </p>
        )}
        <div
          tabIndex={0}
          className="scroll-region overflow-x-auto rounded-md border border-border bg-surface"
        >
          <table className="w-full min-w-[36rem] text-small" data-testid="is-dividends">
            <caption className="sr-only">{t('ifrsStatements.dividends.title')}</caption>
            <thead className="text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('ifrsStatements.dividends.entity')}
                </th>
                <th scope="col" className="px-3 py-2 text-end font-medium">
                  {t('ifrsStatements.dividends.minority')}
                </th>
                <th scope="col" className="px-3 py-2 text-end font-medium">
                  {t('ifrsStatements.dividends.amount')}
                </th>
                <th scope="col">
                  <span className="sr-only">{t('ifrsStatements.dividends.save')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {view.dividendEntities.map((e) => (
                <DividendRow
                  key={`${view.version}-${e.entity}-${entered(e.entity) ?? 'none'}`}
                  version={view.version}
                  entity={e}
                  cents={entered(e.entity)}
                  canEdit={view.canEdit}
                />
              ))}
            </tbody>
          </table>
        </div>
      </CardBody>
    </Card>
  );
}
