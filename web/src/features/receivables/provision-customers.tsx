import { Pencil, Plus } from 'lucide-react';
import { useState } from 'react';
import type { ProvisionCustomer } from '@/backend/generated/ProvisionCustomer';
import type { ProvisionRuleRequest } from '@/backend/generated/ProvisionRuleRequest';
import type { ProvisionView } from '@/backend/generated/ProvisionView';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { money } from '@/features/assets/format';
import { errorMessage } from '@/lib/errors';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { RuleDialog } from './rule-dialog';
import { useProvisionRuleSave } from './use-receivables';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';

function RuleChip({ c }: { c: ProvisionCustomer }) {
  const { t } = useCodeT();
  if (!c.rule) return <span className="text-text-3">{t('receivables.rule.grid')}</span>;
  return c.rule.kind === 'EXCLUDE' ? (
    <StatusChip tone="neutral">{t('receivables.rule.exclude')}</StatusChip>
  ) : (
    <StatusChip tone="accent">{t('receivables.rule.forced', { rate: formatBps(c.rule.rateBps) })}</StatusChip>
  );
}

interface Props {
  view: ProvisionView;
  currency: string;
  /** Entities where the user may set an exception. */
  editable: { code: string; name: string }[];
}

/** Customers to provision, and the exceptions set for some of them. */
export function ProvisionCustomers({ view, currency, editable }: Props) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const push = useToasts((s) => s.push);
  const save = useProvisionRuleSave();
  const [editing, setEditing] = useState<{ req: ProvisionRuleRequest; isNew: boolean } | null>(null);
  const close = () => {
    save.reset();
    setEditing(null);
  };
  return (
    <ChartFrame
      title={t('receivables.provision.customersTitle')}
      subtitle={t('receivables.provision.customersSubtitle', { n: view.customers.length, currency })}
      source={t('receivables.provision.customersSource')}
      figure={t('receivables.figure', { n: 9 })}
      titleId="rc-prov-customers-title"
      actions={
        editable.length > 0 ? (
          <Button
            variant="secondary"
            size="sm"
            data-testid="rc-rule-add"
            onClick={() =>
              setEditing({
                req: { entity: editable[0]?.code ?? '', customer: '', rule: null, reason: '' },
                isNew: true,
              })
            }
          >
            <Plus aria-hidden="true" />
            {t('receivables.rule.add')}
          </Button>
        ) : undefined
      }
    >
      {view.customers.length === 0 ? (
        <p className="text-small text-text-3">{t('receivables.provision.noCustomers')}</p>
      ) : (
        <div
          tabIndex={0}
          className="scroll-region max-h-[28rem] overflow-auto rounded-md border border-border bg-surface"
        >
          <table className="w-full text-small" data-testid="rc-prov-customers">
            <caption className="sr-only">{t('receivables.provision.customersTitle')}</caption>
            <thead className="sticky top-0 z-10 bg-surface text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('receivables.debtors.customer')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.provision.debit')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.debtors.over90')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.provision.base')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('receivables.provision.proposed')}
                </th>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('receivables.rule.kind')}
                </th>
                <th scope="col" className="px-3 py-2">
                  <span className="sr-only">{t('receivables.sources.actions')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {view.customers.map((c) => (
                <tr
                  key={`${c.entity}|${c.customer}`}
                  className="border-t border-border"
                  data-testid={`rc-prov-${c.entity}-${c.customer}`}
                >
                  <th scope="row" className="min-w-48 px-3 py-2 text-start font-medium">
                    <span className="me-2 font-mono text-caption text-text-3">
                      {c.entity} · {c.customer}
                    </span>
                    {c.name ?? <span className="text-text-3 italic">{t('receivables.debtors.hidden')}</span>}
                  </th>
                  <td className={CELL}>{money(c.debit, unit)}</td>
                  <td className={CELL}>{money(c.over90, unit)}</td>
                  <td className={CELL}>{money(c.base, unit)}</td>
                  <td className={`${CELL} font-medium`}>{money(c.proposed, unit)}</td>
                  <td className="max-w-64 px-3 py-2">
                    <div className="flex flex-col items-start gap-1">
                      <RuleChip c={c} />
                      {c.reason ? <span className="text-caption text-text-2">{c.reason}</span> : null}
                    </div>
                  </td>
                  <td className="px-3 py-2 text-end">
                    {c.canEdit ? (
                      <Button
                        variant="ghost"
                        size="icon"
                        aria-label={t('receivables.rule.editTitle', {
                          customer: `${c.entity} · ${c.customer}`,
                        })}
                        data-testid={`rc-rule-edit-${c.entity}-${c.customer}`}
                        onClick={() =>
                          setEditing({
                            req: {
                              entity: c.entity,
                              customer: c.customer,
                              rule: c.rule,
                              reason: c.reason ?? '',
                            },
                            isNew: false,
                          })
                        }
                      >
                        <Pencil aria-hidden="true" />
                      </Button>
                    ) : null}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {editing ? (
        <RuleDialog
          initial={editing.req}
          isNew={editing.isNew}
          entities={editable}
          pending={save.isPending}
          error={save.isError ? errorMessage(t, save.error) : null}
          onClose={close}
          onSubmit={(req) =>
            save.mutate(req, {
              onSuccess: () => {
                push({ text: t('receivables.rule.saved', { customer: `${req.entity} · ${req.customer}` }) });
                close();
              },
            })
          }
        />
      ) : null}
    </ChartFrame>
  );
}
