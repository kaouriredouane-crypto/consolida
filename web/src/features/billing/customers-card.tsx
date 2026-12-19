import { Pencil, Plus, Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { BillingView } from '@/backend/generated/BillingView';
import type { Customer } from '@/backend/generated/Customer';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { money } from '@/features/assets/format';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { CustomerDialog } from './customer-dialog';
import { useCustomerDelete, useCustomerSave } from './use-billing';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';

/** Customers of the entity with what each owes. */
export function CustomersCard({ view, currency }: { view: BillingView; currency: string }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const push = useToasts((s) => s.push);
  const save = useCustomerSave();
  const remove = useCustomerDelete();
  const [editing, setEditing] = useState<Customer | 'new' | null>(null);
  const [deleting, setDeleting] = useState<Customer | null>(null);
  const close = () => {
    save.reset();
    remove.reset();
    setEditing(null);
    setDeleting(null);
  };
  return (
    <ChartFrame
      title={t('billing.customers.title')}
      subtitle={t('billing.customers.subtitle', { n: view.customers.length, currency })}
      source={t('billing.source')}
      figure={t('receivables.figure', { n: 3 })}
      titleId="bl-customers-title"
      actions={
        view.canEdit ? (
          <Button size="sm" onClick={() => setEditing('new')} data-testid="bl-customer-new">
            <Plus aria-hidden="true" />
            {t('billing.customers.new')}
          </Button>
        ) : undefined
      }
    >
      {view.customers.length === 0 ? (
        <p className="text-small text-text-3">{t('billing.customers.none')}</p>
      ) : (
        <div tabIndex={0} className="scroll-region overflow-auto rounded-md border border-border bg-surface">
          <table className="w-full text-small" data-testid="bl-customers">
            <caption className="sr-only">{t('billing.customers.title')}</caption>
            <thead className="bg-surface text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('billing.customer.name')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('billing.customer.terms')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('billing.customers.open')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('billing.customers.overdue')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('billing.customers.advances')}
                </th>
                <th scope="col" className="px-3 py-2">
                  <span className="sr-only">{t('receivables.sources.actions')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {view.customers.map(({ customer: c, open, overdue, advances }) => (
                <tr key={c.code} className="border-t border-border" data-testid={`bl-customer-${c.code}`}>
                  <th scope="row" className="min-w-48 px-3 py-2 text-start font-medium">
                    <span className="me-2 font-mono text-caption text-text-3">{c.code}</span>
                    {view.namesVisible ? (
                      c.name
                    ) : (
                      <span className="text-text-3 italic">{t('receivables.debtors.hidden')}</span>
                    )}
                    {c.active ? null : (
                      <StatusChip className="ms-2">{t('billing.customer.inactive')}</StatusChip>
                    )}
                  </th>
                  <td className="px-3 py-2 whitespace-nowrap text-text-2">
                    {t(c.business ? 'billing.customers.businessTerms' : 'billing.customers.personTerms', {
                      n: c.termsDays,
                    })}
                  </td>
                  <td className={CELL}>{money(open, unit)}</td>
                  <td className={`${CELL} ${overdue > 0 ? 'font-medium text-negative-text' : ''}`}>
                    {money(overdue, unit)}
                  </td>
                  <td className={CELL}>{money(-advances, unit)}</td>
                  <td className="px-3 py-2 text-end whitespace-nowrap">
                    {view.canEdit ? (
                      <>
                        <Button
                          variant="ghost"
                          size="icon"
                          aria-label={t('billing.customer.editTitle', { code: c.code })}
                          data-testid={`bl-customer-edit-${c.code}`}
                          onClick={() => setEditing(c)}
                        >
                          <Pencil aria-hidden="true" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon"
                          aria-label={t('billing.customer.deleteTitle', { code: c.code })}
                          data-testid={`bl-customer-delete-${c.code}`}
                          onClick={() => setDeleting(c)}
                        >
                          <Trash2 aria-hidden="true" />
                        </Button>
                      </>
                    ) : null}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {editing ? (
        <CustomerDialog
          entity={view.entity}
          customer={editing === 'new' ? null : editing}
          pending={save.isPending}
          error={save.isError ? errorMessage(t, save.error) : null}
          onClose={close}
          onSubmit={(req) =>
            save.mutate(req, {
              onSuccess: () => {
                push({ text: t('billing.customer.saved', { code: req.customer.code.trim().toUpperCase() }) });
                close();
              },
            })
          }
        />
      ) : null}
      <ConfirmDialog
        open={deleting !== null}
        title={t('billing.customer.deleteTitle', { code: deleting?.code ?? '' })}
        body={t('billing.customer.deleteBody')}
        confirmLabel={t('billing.delete')}
        cancelLabel={t('settings.cancel')}
        pending={remove.isPending}
        error={remove.isError ? errorMessage(t, remove.error) : null}
        onCancel={close}
        onConfirm={() => {
          if (!deleting) return;
          remove.mutate({ entity: view.entity, id: deleting.code }, { onSuccess: close });
        }}
      />
    </ChartFrame>
  );
}
