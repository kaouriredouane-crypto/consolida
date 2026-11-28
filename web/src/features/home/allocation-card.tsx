import { CircleCheck } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardFooter, CardHeader } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { formatCents, formatDecimalString } from '@/lib/format';
import { DEMO_ALLOCATION, useDemoAllocation } from './queries';

export function AllocationCard() {
  const { t } = useTranslation();
  const allocation = useDemoAllocation();

  return (
    <Card aria-labelledby="allocation-title" data-testid="allocation-card">
      <CardHeader
        titleId="allocation-title"
        title={t('home.allocation.title')}
        subtitle={t('home.allocation.subtitle')}
      />
      <CardBody>
        {allocation.isError ? (
          <div role="alert" className="flex items-center justify-between gap-4 rounded-sm bg-surface-2 p-4">
            <p className="text-body text-text-2">{t('states.errorTitle')}</p>
            <Button variant="secondary" size="sm" onClick={() => void allocation.refetch()}>
              {t('states.retry')}
            </Button>
          </div>
        ) : (
          <table className="w-full text-body">
            <thead>
              <tr className="border-b border-border text-text-3">
                <th scope="col" className="caption-label py-2 text-start">
                  {t('home.allocation.bu')}
                </th>
                <th scope="col" className="caption-label py-2 text-end">
                  {t('home.allocation.key')}
                </th>
                <th scope="col" className="caption-label py-2 text-end">
                  {t('home.allocation.amount')}
                </th>
              </tr>
            </thead>
            <tbody>
              {DEMO_ALLOCATION.rows.map((row, index) => {
                const part = allocation.data?.[index];
                return (
                  <tr key={row.key} className="border-b border-border">
                    <th scope="row" className="py-2.5 text-start font-normal">
                      {t(`home.allocation.rows.${row.key}`)}
                    </th>
                    <td className="py-2.5 text-end tabular text-text-2">{formatDecimalString(row.weight)}</td>
                    <td className="py-2.5 text-end tabular" data-testid={`allocation-${row.key}`}>
                      {part === undefined ? <Skeleton className="ms-auto h-4 w-24" /> : formatCents(part)}
                    </td>
                  </tr>
                );
              })}
            </tbody>
            <tfoot>
              <tr className="border-t-2 border-text-3/40 font-semibold">
                <th scope="row" className="pt-2.5 text-start">
                  {t('home.allocation.total')}
                </th>
                <td />
                <td className="pt-2.5 text-end tabular" data-testid="allocation-total">
                  {formatCents(DEMO_ALLOCATION.totalCents)}
                </td>
              </tr>
            </tfoot>
          </table>
        )}
        {allocation.data ? (
          <p className="mt-4 flex items-center gap-2 text-small text-text-2">
            <CircleCheck className="size-4 text-positive" aria-hidden="true" />
            {t('home.allocation.check')}
          </p>
        ) : null}
      </CardBody>
      <CardFooter>{t('home.allocation.source')}</CardFooter>
    </Card>
  );
}
