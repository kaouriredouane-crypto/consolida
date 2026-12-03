import { ArrowRight } from 'lucide-react';
import type { AllocationStep } from '@/backend/generated/AllocationStep';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { EmptyState } from '@/components/ui/empty-state';
import { StatusChip } from '@/components/ui/status-chip';
import { formatAmount, formatBps, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import type { Labels } from './use-consolidation';

/** Weight in its own unit: basis points, income cents or driver hundredths. */
function weightText(method: string, weight: number, unit: Unit, locale: string): string {
  if (method === 'FIXED') return formatBps(weight);
  if (method === 'REVENUE') return formatAmount(weight, unit);
  return (weight / 100).toLocaleString(locale, { maximumFractionDigits: 2 });
}

/** Step-down allocation detail (EX-C22): one card per key and version. */
export function AllocationTab({
  steps,
  labels,
  unit,
  enabled,
}: {
  steps: AllocationStep[];
  labels: Labels;
  unit: Unit;
  enabled: boolean;
}) {
  const { t, tc, locale } = useCodeT();
  if (!enabled) {
    return (
      <EmptyState
        title={t('consolidation.allocation.offTitle')}
        body={t('consolidation.allocation.offBody')}
      />
    );
  }
  if (steps.length === 0) {
    return (
      <EmptyState
        title={t('consolidation.allocation.emptyTitle')}
        body={t('consolidation.allocation.emptyBody')}
      />
    );
  }
  return (
    <div className="grid gap-4 lg:grid-cols-2" data-testid="conso-allocations">
      {steps.map((s) => {
        const id = `alloc-${s.version}-${s.key}-${s.period}`;
        return (
          <Card key={id} aria-labelledby={id} data-testid="allocation-step">
            <CardHeader
              titleId={id}
              title={
                <span className="inline-flex flex-wrap items-center gap-2">
                  {labels.bu(s.sourceBu)}
                  <ArrowRight aria-hidden="true" className="size-4 text-text-3 rtl:rotate-180" />
                  <span className="text-text-2">{s.key}</span>
                </span>
              }
              subtitle={t('consolidation.allocation.subtitle', {
                version: s.version,
                order: String(s.order),
                method: tc(`consolidation.allocation.methods.${s.method}`),
              })}
              action={<span className="text-h3 font-semibold tabular">{formatAmount(s.amount, unit)}</span>}
            />
            <CardBody>
              {s.warning ? (
                <StatusChip tone="warning">{tc(s.warning)}</StatusChip>
              ) : (
                <table className="w-full text-body">
                  <caption className="sr-only">{t('consolidation.allocation.shares')}</caption>
                  <thead>
                    <tr className="border-b border-border text-small text-text-3">
                      <th scope="col" className="py-2 text-start font-medium">
                        {t('common.bu')}
                      </th>
                      <th scope="col" className="py-2 text-end font-medium">
                        {t('consolidation.allocation.weight')}
                      </th>
                      <th scope="col" className="py-2 text-end font-medium">
                        {t('consolidation.allocation.received')}
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    {s.shares.map((x) => (
                      <tr key={x.bu} className="border-b border-border/60 last:border-b-0">
                        <td className="py-1.5">{labels.bu(x.bu)}</td>
                        <td className="py-1.5 text-end tabular text-text-2">
                          {weightText(s.method, x.weight, unit, locale)}
                        </td>
                        <td className="py-1.5 text-end tabular">{formatAmount(x.cents, unit)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </CardBody>
          </Card>
        );
      })}
    </div>
  );
}
