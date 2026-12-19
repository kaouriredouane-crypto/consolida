import { useState } from 'react';
import { EmptyAction } from '@/components/ui/empty-action';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { Field, Select } from '@/components/ui/field';
import { PageHeader } from '@/components/ui/page-header';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { useFilters } from '@/stores/filters';
import { BillingBand } from './billing-band';
import { CustomersCard } from './customers-card';
import { DocumentsCard } from './documents-card';
import { PaymentsCard } from './payments-card';
import { useBilling } from './use-billing';

type Tab = 'documents' | 'payments' | 'customers';

/**
 * Customer billing (v2.4.0): customers, invoices and credit notes, receipts
 * and lettering. What is issued here feeds the customer accounts (aged
 * balance, DSO, provisions, reminders).
 */
export function BillingPage() {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const structure = useStructure();
  const entities = structure.data?.entities ?? [];
  const [picked, setPicked] = useState<string | null>(null);
  const entity = picked ?? entities[0]?.entity.code ?? null;
  const view = useBilling(entity ? { entity } : null);
  const data = view.data;
  const [tab, setTab] = useState<Tab>('documents');

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.business'), t('nav.billing')]}
      title={t('billing.title')}
      subtitle={t('billing.subtitle')}
    />
  );
  if (structure.isError || view.isError)
    return (
      <div className="flex flex-col gap-6">
        {header}
        <ErrorState onRetry={() => void view.refetch()} message={errorMessage(t, view.error)} />
      </div>
    );
  if (structure.data && entities.length === 0)
    return (
      <div className="flex flex-col gap-6" data-testid="bl-empty">
        {header}
        <EmptyState
          title={t('billing.empty.title')}
          body={t('billing.empty.body')}
          action={<EmptyAction kind="structure" />}
        />
      </div>
    );
  if (!data || !entity)
    return (
      <div className="flex flex-col gap-6" data-testid="bl-loading">
        {header}
        <Skeleton className="h-16 w-full" />
        <Skeleton className="h-40 w-full" />
        <Skeleton className="h-80 w-full" />
      </div>
    );

  const currency = `${unit === 'kMAD' ? 'k ' : unit === 'MMAD' ? 'M ' : ''}${data.currency}`;
  return (
    <div className="flex flex-col gap-8" data-testid="billing">
      {header}
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2" data-testid="bl-toolbar">
        <Field label={t('globalBudget.toolbar.entity')}>
          {({ id }) => (
            <Select
              id={id}
              value={entity}
              data-testid="bl-entity"
              onChange={(e) => setPicked(e.target.value)}
            >
              {entities.map((n) => (
                <option key={n.entity.code} value={n.entity.code}>
                  {n.entity.code} · {n.entity.name}
                </option>
              ))}
            </Select>
          )}
        </Field>
      </div>
      <BillingBand view={data} />
      <SegmentedControl<Tab>
        label={t('billing.tabs.label')}
        value={tab}
        onChange={setTab}
        testId="bl-tabs"
        options={[
          { value: 'documents', label: t('billing.tabs.documents') },
          { value: 'payments', label: t('billing.tabs.payments') },
          { value: 'customers', label: t('billing.tabs.customers') },
        ]}
      />
      {tab === 'documents' ? (
        <DocumentsCard view={data} currency={currency} />
      ) : tab === 'payments' ? (
        <PaymentsCard view={data} currency={currency} />
      ) : (
        <CustomersCard view={data} currency={currency} />
      )}
      {data.canEdit ? null : <p className="text-small text-text-3">{t('billing.readOnly')}</p>}
    </div>
  );
}
