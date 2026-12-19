import { BookOpen, FilePlus2, Pencil, Stamp, Trash2, Undo2 } from 'lucide-react';
import { useState } from 'react';
import type { BillingView } from '@/backend/generated/BillingView';
import type { Document } from '@/backend/generated/Document';
import type { DocumentRow } from '@/backend/generated/DocumentRow';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { money, shortDate } from '@/features/assets/format';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { blankInvoice, creditNoteOf, DocumentDialog } from './document-dialog';
import { EntryPanel } from './entry-panel';
import { docState, stateTone } from './format';
import { useDocumentDelete, useDocumentIssue, useDocumentSave } from './use-billing';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';

/** Invoices and credit notes of the entity, newest first. */
export function DocumentsCard({ view, currency }: { view: BillingView; currency: string }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const push = useToasts((s) => s.push);
  const save = useDocumentSave();
  const issue = useDocumentIssue();
  const remove = useDocumentDelete();
  const [editing, setEditing] = useState<Document | null>(null);
  const [issuing, setIssuing] = useState<DocumentRow | null>(null);
  const [deleting, setDeleting] = useState<DocumentRow | null>(null);
  const [entry, setEntry] = useState<DocumentRow | null>(null);
  const close = () => {
    for (const m of [save, issue, remove]) m.reset();
    setEditing(null);
    setIssuing(null);
    setDeleting(null);
  };
  const name = (r: DocumentRow) =>
    r.document.number ?? t('billing.document.draftOf', { date: shortDate(r.document.date) });
  const icon = (label: string, testId: string, onClick: () => void, Icon: typeof Pencil) => (
    <Button variant="ghost" size="icon" aria-label={label} data-testid={testId} onClick={onClick}>
      <Icon aria-hidden="true" />
    </Button>
  );
  return (
    <ChartFrame
      title={t('billing.documents.title')}
      subtitle={t('billing.documents.subtitle', { n: view.documents.length, currency })}
      source={t('billing.source')}
      figure={t('receivables.figure', { n: 1 })}
      titleId="bl-documents-title"
      actions={
        view.canEdit ? (
          <Button
            size="sm"
            disabled={!view.customers.some((c) => c.customer.active)}
            onClick={() => setEditing(blankInvoice(view))}
            data-testid="bl-document-new"
          >
            <FilePlus2 aria-hidden="true" />
            {t('billing.documents.new')}
          </Button>
        ) : undefined
      }
    >
      {view.gaps.length > 0 ? (
        <p className="mb-3 text-small font-medium text-warning-text" data-testid="bl-gaps">
          {t('billing.documents.gaps', { numbers: view.gaps.join(', ') })}
        </p>
      ) : null}
      {view.documents.length === 0 ? (
        <p className="text-small text-text-3">
          {t(view.customers.length === 0 ? 'billing.documents.noCustomer' : 'billing.documents.none')}
        </p>
      ) : (
        <div
          tabIndex={0}
          className="scroll-region max-h-[36rem] overflow-auto rounded-md border border-border bg-surface"
        >
          <table className="w-full text-small" data-testid="bl-documents">
            <caption className="sr-only">{t('billing.documents.title')}</caption>
            <thead className="sticky top-0 z-10 bg-surface text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('billing.documents.number')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('billing.document.customer')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('billing.document.due')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('billing.documents.base')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('billing.documents.total')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('billing.documents.open')}
                </th>
                <th scope="col" className="px-3 py-2">
                  <span className="sr-only">{t('receivables.sources.actions')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {view.documents.map((r) => {
                const d = r.document;
                const state = docState(r);
                return (
                  <tr
                    key={d.id}
                    className="border-t border-border"
                    data-testid={`bl-document-${d.number ?? d.id}`}
                  >
                    <th scope="row" className="px-3 py-2 text-start font-medium whitespace-nowrap">
                      <span className="font-mono">{name(r)}</span>
                      <span className="ms-2 text-caption text-text-3 tabular">{shortDate(d.date)}</span>
                      <StatusChip tone={stateTone(state)} className="ms-2">
                        {t(`billing.states.${state}`)}
                      </StatusChip>
                      {d.origin ? <span className="ms-2 text-caption text-text-3">{d.origin}</span> : null}
                    </th>
                    <td className="px-3 py-2 font-mono text-caption">{d.customer}</td>
                    <td className="px-3 py-2 tabular whitespace-nowrap">{shortDate(d.due)}</td>
                    <td className={CELL}>{money(r.totals.base, unit)}</td>
                    <td className={CELL}>
                      {money(d.kind === 'CREDIT_NOTE' ? -r.totals.total : r.totals.total, unit)}
                    </td>
                    <td className={CELL}>{r.open === null ? '' : money(r.open, unit)}</td>
                    <td className="px-3 py-2 text-end whitespace-nowrap">
                      {icon(
                        t('billing.entry.show', { doc: name(r) }),
                        `bl-entry-${d.id}`,
                        () => setEntry(r),
                        BookOpen,
                      )}
                      {view.canEdit && d.status === 'DRAFT' ? (
                        <>
                          {icon(
                            t('billing.document.edit', { doc: name(r) }),
                            `bl-document-edit-${d.id}`,
                            () => setEditing(d),
                            Pencil,
                          )}
                          {icon(
                            t('billing.document.issue', { doc: name(r) }),
                            `bl-document-issue-${d.id}`,
                            () => setIssuing(r),
                            Stamp,
                          )}
                          {icon(
                            t('billing.document.delete', { doc: name(r) }),
                            `bl-document-delete-${d.id}`,
                            () => setDeleting(r),
                            Trash2,
                          )}
                        </>
                      ) : null}
                      {view.canEdit && d.status === 'ISSUED' && d.kind === 'INVOICE'
                        ? icon(
                            t('billing.document.credit', { doc: name(r) }),
                            `bl-document-credit-${d.id}`,
                            () => setEditing(creditNoteOf(r.document, view.today)),
                            Undo2,
                          )
                        : null}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
      {editing ? (
        <DocumentDialog
          view={view}
          document={editing}
          pending={save.isPending}
          error={save.isError ? errorMessage(t, save.error) : null}
          onClose={close}
          onSubmit={(req) =>
            save.mutate(req, {
              onSuccess: () => {
                push({ text: t('billing.document.saved') });
                close();
              },
            })
          }
        />
      ) : null}
      <ConfirmDialog
        open={issuing !== null}
        tone="primary"
        title={t('billing.document.issueTitle')}
        body={t('billing.document.issueBody')}
        confirmLabel={t('billing.document.issueConfirm')}
        cancelLabel={t('settings.cancel')}
        pending={issue.isPending}
        error={issue.isError ? errorMessage(t, issue.error) : null}
        onCancel={close}
        onConfirm={() => {
          if (!issuing) return;
          issue.mutate(
            { entity: view.entity, id: issuing.document.id },
            {
              onSuccess: (number) => {
                push({ text: t('billing.document.issued', { number }) });
                close();
              },
            },
          );
        }}
      />
      <ConfirmDialog
        open={deleting !== null}
        title={t('billing.document.deleteTitle')}
        body={t('billing.document.deleteBody')}
        confirmLabel={t('billing.delete')}
        cancelLabel={t('settings.cancel')}
        pending={remove.isPending}
        error={remove.isError ? errorMessage(t, remove.error) : null}
        onCancel={close}
        onConfirm={() => {
          if (!deleting) return;
          remove.mutate({ entity: view.entity, id: deleting.document.id }, { onSuccess: close });
        }}
      />
      <EntryPanel
        entry={entry ? { title: t('billing.entry.title', { doc: name(entry) }), lines: entry.entry } : null}
        onClose={() => setEntry(null)}
      />
    </ChartFrame>
  );
}
