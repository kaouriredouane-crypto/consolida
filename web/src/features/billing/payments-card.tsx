import { BookOpen, Pencil, Plus, Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { BillingView } from '@/backend/generated/BillingView';
import type { Payment } from '@/backend/generated/Payment';
import type { PaymentRow } from '@/backend/generated/PaymentRow';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { useToasts } from '@/components/ui/toast';
import { money, shortDate } from '@/features/assets/format';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { EntryPanel } from './entry-panel';
import { PaymentDialog } from './payment-dialog';
import { usePaymentDelete, usePaymentSave } from './use-billing';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';

/** Receipts of the entity and the invoices each one settles. */
export function PaymentsCard({ view, currency }: { view: BillingView; currency: string }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const push = useToasts((s) => s.push);
  const save = usePaymentSave();
  const remove = usePaymentDelete();
  const [editing, setEditing] = useState<Payment | 'new' | null>(null);
  const [deleting, setDeleting] = useState<PaymentRow | null>(null);
  const [entry, setEntry] = useState<PaymentRow | null>(null);
  const close = () => {
    save.reset();
    remove.reset();
    setEditing(null);
    setDeleting(null);
  };
  const name = (p: Payment) => p.reference || shortDate(p.date);
  return (
    <ChartFrame
      title={t('billing.payments.title')}
      subtitle={t('billing.payments.subtitle', { n: view.payments.length, currency })}
      source={t('billing.source')}
      figure={t('receivables.figure', { n: 2 })}
      titleId="bl-payments-title"
      actions={
        view.canEdit ? (
          <Button
            size="sm"
            disabled={!view.customers.some((c) => c.customer.active)}
            onClick={() => setEditing('new')}
            data-testid="bl-payment-new"
          >
            <Plus aria-hidden="true" />
            {t('billing.payments.new')}
          </Button>
        ) : undefined
      }
    >
      {view.payments.length === 0 ? (
        <p className="text-small text-text-3">{t('billing.payments.none')}</p>
      ) : (
        <div
          tabIndex={0}
          className="scroll-region max-h-[36rem] overflow-auto rounded-md border border-border bg-surface"
        >
          <table className="w-full text-small" data-testid="bl-payments">
            <caption className="sr-only">{t('billing.payments.title')}</caption>
            <thead className="sticky top-0 z-10 bg-surface text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('billing.payment.date')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('billing.document.customer')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('billing.payments.settles')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('billing.payment.amount')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('billing.payments.advance')}
                </th>
                <th scope="col" className="px-3 py-2">
                  <span className="sr-only">{t('receivables.sources.actions')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {view.payments.map((r) => {
                const p = r.payment;
                return (
                  <tr key={p.id} className="border-t border-border" data-testid={`bl-payment-${p.id}`}>
                    <th scope="row" className="px-3 py-2 text-start font-medium whitespace-nowrap">
                      <span className="tabular">{shortDate(p.date)}</span>
                      <span className="ms-2 text-caption text-text-3">
                        {t(`billing.modes.${p.mode}`)}
                        {p.reference ? ` · ${p.reference}` : ''}
                      </span>
                    </th>
                    <td className="px-3 py-2 font-mono text-caption">{p.customer}</td>
                    <td className="px-3 py-2 font-mono text-caption">
                      {p.allocations.map((a) => a.invoice).join(', ') || '—'}
                    </td>
                    <td className={CELL}>{money(p.amount, unit)}</td>
                    <td className={`${CELL} ${r.unallocated > 0 ? 'text-accent' : ''}`}>
                      {money(r.unallocated, unit)}
                    </td>
                    <td className="px-3 py-2 text-end whitespace-nowrap">
                      <Button
                        variant="ghost"
                        size="icon"
                        aria-label={t('billing.entry.show', { doc: name(p) })}
                        data-testid={`bl-entry-${p.id}`}
                        onClick={() => setEntry(r)}
                      >
                        <BookOpen aria-hidden="true" />
                      </Button>
                      {view.canEdit ? (
                        <>
                          <Button
                            variant="ghost"
                            size="icon"
                            aria-label={t('billing.payment.edit', { doc: name(p) })}
                            data-testid={`bl-payment-edit-${p.id}`}
                            onClick={() => setEditing(p)}
                          >
                            <Pencil aria-hidden="true" />
                          </Button>
                          <Button
                            variant="ghost"
                            size="icon"
                            aria-label={t('billing.payment.delete', { doc: name(p) })}
                            data-testid={`bl-payment-delete-${p.id}`}
                            onClick={() => setDeleting(r)}
                          >
                            <Trash2 aria-hidden="true" />
                          </Button>
                        </>
                      ) : null}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
      {editing ? (
        <PaymentDialog
          view={view}
          payment={editing === 'new' ? null : editing}
          pending={save.isPending}
          error={save.isError ? errorMessage(t, save.error) : null}
          onClose={close}
          onSubmit={(req) =>
            save.mutate(req, {
              onSuccess: () => {
                push({ text: t('billing.payment.saved') });
                close();
              },
            })
          }
        />
      ) : null}
      <ConfirmDialog
        open={deleting !== null}
        title={t('billing.payment.deleteTitle')}
        body={t('billing.payment.deleteBody')}
        confirmLabel={t('billing.delete')}
        cancelLabel={t('settings.cancel')}
        pending={remove.isPending}
        error={remove.isError ? errorMessage(t, remove.error) : null}
        onCancel={close}
        onConfirm={() => {
          if (!deleting) return;
          remove.mutate({ entity: view.entity, id: deleting.payment.id }, { onSuccess: close });
        }}
      />
      <EntryPanel
        entry={
          entry ? { title: t('billing.entry.title', { doc: name(entry.payment) }), lines: entry.entry } : null
        }
        onClose={() => setEntry(null)}
      />
    </ChartFrame>
  );
}
