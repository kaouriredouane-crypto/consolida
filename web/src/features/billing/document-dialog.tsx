import { useState } from 'react';
import type { BillingView } from '@/backend/generated/BillingView';
import type { Document } from '@/backend/generated/Document';
import type { DocumentSaveRequest } from '@/backend/generated/DocumentSaveRequest';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useCodeT } from '@/lib/i18n-helpers';
import { scaledToText } from '@/lib/parse-input';
import { LinesEditor, newLine, parseLine, type LineDraft } from './lines-editor';

const DATE = /^\d{4}-\d{2}-\d{2}$/;

interface Props {
  view: BillingView;
  /** A draft to change, or a new document (empty `id`), possibly prefilled (credit note). */
  document: Document;
  pending: boolean;
  error: string | null;
  onSubmit: (req: DocumentSaveRequest) => void;
  onClose: () => void;
}

/** A blank invoice of the entity, dated today. */
export function blankInvoice(view: BillingView): Document {
  return {
    entity: view.entity,
    id: '',
    kind: 'INVOICE',
    status: 'DRAFT',
    number: null,
    date: view.today,
    due: null,
    customer: view.customers.find((c) => c.customer.active)?.customer.code ?? '',
    lines: [],
    origin: null,
    exemption: '',
    note: '',
  };
}

/** A draft credit note that cancels an issued invoice, its lines copied. */
export function creditNoteOf(invoice: Document, today: string): Document {
  return {
    ...invoice,
    id: '',
    kind: 'CREDIT_NOTE',
    status: 'DRAFT',
    number: null,
    date: today,
    due: null,
    origin: invoice.number,
    note: '',
  };
}

const toDraft = (d: Document, vat: number): LineDraft[] =>
  d.lines.length === 0
    ? [newLine(vat)]
    : d.lines.map((l) => ({
        label: l.label,
        qty: scaledToText(l.qtyMilli, 3),
        unit: scaledToText(l.unitCents),
        discount: l.discountBps === 0 ? '' : scaledToText(l.discountBps),
        vatBps: l.vatBps,
        account: l.account,
      }));

/** Draft invoice or credit note; issuing it (numbering, freezing) is a separate step. */
export function DocumentDialog({ view, document: start, pending, error, onSubmit, onClose }: Props) {
  const { t } = useCodeT();
  const [d, setD] = useState<Document>(start);
  const vatOf = (code: string) =>
    view.customers.find((c) => c.customer.code === code)?.customer.defaultVatBps ?? 2000;
  const [lines, setLines] = useState<LineDraft[]>(toDraft(start, vatOf(start.customer)));
  const parsed = lines.map(parseLine);
  const exempt = lines.some((l) => l.vatBps === 0);
  const credit = d.kind === 'CREDIT_NOTE';
  const canSubmit =
    d.customer !== '' &&
    DATE.test(d.date) &&
    (d.due === null || DATE.test(d.due)) &&
    parsed.every((p) => p !== null) &&
    (!exempt || d.exemption.trim() !== '');
  const set = <K extends keyof Document>(k: K, v: Document[K]) => setD((x) => ({ ...x, [k]: v }));
  const customers = view.customers.filter((c) => c.customer.active || c.customer.code === d.customer);
  const title = start.id
    ? t(credit ? 'billing.document.editCredit' : 'billing.document.editInvoice')
    : t(credit ? 'billing.document.newCredit' : 'billing.document.newInvoice', { origin: d.origin ?? '' });
  return (
    <FormDialog
      open
      wide
      title={title}
      body={t('billing.document.body')}
      submitLabel={t('billing.document.saveDraft')}
      cancelLabel={t('settings.cancel')}
      canSubmit={canSubmit}
      pending={pending}
      error={error}
      testId="bl-document-dialog"
      onCancel={onClose}
      onSubmit={() => onSubmit({ document: { ...d, lines: parsed.flatMap((p) => (p ? [p] : [])) } })}
    >
      <div className="flex flex-col gap-4">
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
          <Field label={t('billing.document.customer')}>
            {({ id }) => (
              <Select
                id={id}
                value={d.customer}
                disabled={credit}
                data-testid="bl-document-customer"
                onChange={(e) => set('customer', e.target.value)}
              >
                {customers.map(({ customer: c }) => (
                  <option key={c.code} value={c.code}>
                    {c.code === c.name ? c.code : `${c.code} · ${c.name}`}
                  </option>
                ))}
              </Select>
            )}
          </Field>
          <Field label={t('billing.document.number')} help={t('billing.document.numberHelp')}>
            {({ id, describedBy }) => (
              <Input
                id={id}
                value={d.number ?? ''}
                maxLength={40}
                aria-describedby={describedBy}
                data-testid="bl-document-number"
                onChange={(e) => set('number', e.target.value === '' ? null : e.target.value)}
              />
            )}
          </Field>
          <Field label={t('billing.document.date')}>
            {({ id }) => (
              <Input
                id={id}
                type="date"
                value={d.date}
                data-testid="bl-document-date"
                onChange={(e) => set('date', e.target.value)}
              />
            )}
          </Field>
          <Field label={t('billing.document.due')} help={t('billing.document.dueHelp')}>
            {({ id, describedBy }) => (
              <Input
                id={id}
                type="date"
                value={d.due ?? ''}
                aria-describedby={describedBy}
                data-testid="bl-document-due"
                onChange={(e) => set('due', e.target.value === '' ? null : e.target.value)}
              />
            )}
          </Field>
        </div>
        <LinesEditor lines={lines} onChange={setLines} />
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          {exempt ? (
            <Field label={t('billing.document.exemption')} help={t('billing.document.exemptionHelp')}>
              {({ id, describedBy }) => (
                <Input
                  id={id}
                  value={d.exemption}
                  maxLength={500}
                  invalid={d.exemption.trim() === ''}
                  aria-describedby={describedBy}
                  data-testid="bl-document-exemption"
                  onChange={(e) => set('exemption', e.target.value)}
                />
              )}
            </Field>
          ) : null}
          <Field label={t('billing.document.note')}>
            {({ id }) => (
              <Input
                id={id}
                value={d.note}
                maxLength={500}
                data-testid="bl-document-note"
                onChange={(e) => set('note', e.target.value)}
              />
            )}
          </Field>
        </div>
      </div>
    </FormDialog>
  );
}
