import { AlertCircle, Eraser, Send } from 'lucide-react';
import { useState } from 'react';
import type { DunningRow } from '@/backend/generated/DunningRow';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { money, shortDate } from '@/features/assets/format';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { DunningDialog } from './dunning-dialog';
import { levelKey, levelTone } from './format';
import { useDunningSave } from './use-receivables';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';

interface Props {
  rows: DunningRow[];
  currency: string;
  /** Closing date of the view, default date of a reminder. */
  closing: string;
}

/** Overdue customers, the reminder level the core proposes and the last reminder sent. */
export function DunningCard({ rows, currency, closing }: Props) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const push = useToasts((s) => s.push);
  const save = useDunningSave();
  const [editing, setEditing] = useState<DunningRow | null>(null);
  const [clearing, setClearing] = useState<DunningRow | null>(null);
  const behind = rows.filter((r) => r.behind).length;
  const label = (r: DunningRow) => `${r.entity} · ${r.customer}`;
  const close = () => {
    save.reset();
    setEditing(null);
    setClearing(null);
  };
  return (
    <ChartFrame
      title={t('receivables.dunning.title')}
      subtitle={t('receivables.dunning.subtitle', { n: rows.length, behind, currency })}
      source={t('receivables.dunning.source')}
      figure={t('receivables.figure', { n: 10 })}
      titleId="rc-dunning-title"
    >
      {rows.length === 0 ? (
        <p className="text-small text-text-3">{t('receivables.dunning.none')}</p>
      ) : (
        <div
          tabIndex={0}
          className="scroll-region max-h-[32rem] overflow-auto rounded-md border border-border bg-surface"
        >
          <table className="w-full text-small" data-testid="rc-dunning">
            <caption className="sr-only">{t('receivables.dunning.title')}</caption>
            <thead className="sticky top-0 z-10 bg-surface text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('receivables.debtors.customer')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.debtors.overdue')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.debtors.over90')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('receivables.dunning.proposed')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('receivables.dunning.last')}
                </th>
                <th scope="col" className="px-3 py-2">
                  <span className="sr-only">{t('receivables.sources.actions')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <tr
                  key={`${r.entity}|${r.customer}`}
                  className="border-t border-border"
                  data-testid={`rc-dunning-${r.entity}-${r.customer}`}
                >
                  <th scope="row" className="min-w-48 px-3 py-2 text-start font-medium">
                    <span className="me-2 font-mono text-caption text-text-3">{label(r)}</span>
                    {r.name ?? <span className="text-text-3 italic">{t('receivables.debtors.hidden')}</span>}
                  </th>
                  <td className={CELL}>{money(r.overdue, unit)}</td>
                  <td className={`${CELL} ${r.over90 > 0 ? 'font-medium text-negative-text' : ''}`}>
                    {money(r.over90, unit)}
                  </td>
                  <td className="px-3 py-2">
                    {r.proposed ? (
                      <StatusChip tone={levelTone(r.proposed)}>{tc(levelKey(r.proposed))}</StatusChip>
                    ) : (
                      <span className="text-text-3">—</span>
                    )}
                  </td>
                  <td className="max-w-72 px-3 py-2">
                    {r.last ? (
                      <div className="flex flex-col gap-0.5">
                        <span className="whitespace-nowrap">
                          {tc(levelKey(r.last.level))}
                          <span className="ms-2 tabular text-text-2">{shortDate(r.last.date)}</span>
                        </span>
                        {r.last.comment ? (
                          <span className="text-caption text-text-2">{r.last.comment}</span>
                        ) : null}
                      </div>
                    ) : (
                      <span className="text-text-3">{t('receivables.dunning.never')}</span>
                    )}
                    {r.behind ? (
                      <span
                        className="mt-1 flex items-center gap-1 text-caption font-medium text-warning-text"
                        data-testid={`rc-dunning-behind-${r.entity}-${r.customer}`}
                      >
                        <AlertCircle className="size-3.5 shrink-0" aria-hidden="true" />
                        {t('receivables.dunning.behind')}
                      </span>
                    ) : null}
                  </td>
                  <td className="px-3 py-2 text-end whitespace-nowrap">
                    {r.canEdit ? (
                      <>
                        {r.last ? (
                          <Button
                            variant="ghost"
                            size="icon"
                            aria-label={t('receivables.dunning.clearTitle', { customer: label(r) })}
                            data-testid={`rc-dunning-clear-${r.entity}-${r.customer}`}
                            onClick={() => setClearing(r)}
                          >
                            <Eraser aria-hidden="true" />
                          </Button>
                        ) : null}
                        <Button
                          variant="ghost"
                          size="icon"
                          aria-label={t('receivables.dunning.dialogTitle', { customer: label(r) })}
                          data-testid={`rc-dunning-edit-${r.entity}-${r.customer}`}
                          onClick={() => setEditing(r)}
                        >
                          <Send aria-hidden="true" />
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
        <DunningDialog
          row={editing}
          today={closing}
          pending={save.isPending}
          error={save.isError ? errorMessage(t, save.error) : null}
          onClose={close}
          onSubmit={(req) =>
            save.mutate(req, {
              onSuccess: () => {
                push({ text: t('receivables.dunning.saved', { customer: label(editing) }) });
                close();
              },
            })
          }
        />
      ) : null}
      <ConfirmDialog
        open={clearing !== null}
        title={t('receivables.dunning.clearTitle', { customer: clearing ? label(clearing) : '' })}
        body={t('receivables.dunning.clearBody')}
        confirmLabel={t('receivables.dunning.clear')}
        cancelLabel={t('settings.cancel')}
        pending={save.isPending}
        error={save.isError ? errorMessage(t, save.error) : null}
        onCancel={close}
        onConfirm={() => {
          if (!clearing) return;
          save.mutate(
            { entity: clearing.entity, customer: clearing.customer, action: null },
            {
              onSuccess: () => {
                push({ text: t('receivables.dunning.cleared', { customer: label(clearing) }) });
                close();
              },
            },
          );
        }}
      />
    </ChartFrame>
  );
}
