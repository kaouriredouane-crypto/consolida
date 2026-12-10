import { Pencil, Plus, Trash2 } from 'lucide-react';
import type { Lease } from '@/backend/generated/Lease';
import type { LeaseRow } from '@/backend/generated/LeaseRow';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { money, shortDate } from '@/features/assets/format';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { rowKey } from './format';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';
const START = 'px-3 py-2 text-start font-medium whitespace-nowrap';

/** Register of the lease contracts with the figures of the fiscal year (IFRS 16). */
export function LeasesCard(props: {
  rows: LeaseRow[];
  editable: string[];
  onAdd: () => void;
  onEdit: (l: Lease) => void;
  onDelete: (l: Lease) => void;
}) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const canAdd = props.editable.length > 0;
  return (
    <Card>
      <CardHeader
        title={t('ifrs.leases.title')}
        subtitle={canAdd ? t('ifrs.leases.subtitle') : t('ifrs.leases.readOnly')}
        action={
          canAdd ? (
            <Button variant="secondary" onClick={props.onAdd} data-testid="ifrs-lease-add">
              <Plus className="size-4" aria-hidden="true" />
              {t('ifrs.leases.add')}
            </Button>
          ) : null
        }
      />
      <CardBody>
        {props.rows.length === 0 ? (
          <p className="text-small text-text-2" data-testid="ifrs-leases-empty">
            {t('ifrs.leases.empty')}
          </p>
        ) : (
          <div
            tabIndex={0}
            className="scroll-region overflow-x-auto rounded-md border border-border bg-surface"
          >
            <table className="w-full min-w-[68rem] text-small" data-testid="ifrs-leases">
              <caption className="sr-only">{t('ifrs.leases.caption')}</caption>
              <thead className="text-caption text-text-3">
                <tr>
                  <th scope="col" className={START}>
                    {t('ifrs.leases.entity')}
                  </th>
                  <th scope="col" className={START}>
                    {t('ifrs.leases.contract')}
                  </th>
                  <th scope="col" className={START}>
                    {t('ifrs.leases.start')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('ifrs.leases.months')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('ifrs.leases.payment')}
                  </th>
                  <th scope="col" className={START}>
                    {t('ifrs.leases.frequency')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('ifrs.leases.rate')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('ifrs.leases.liability')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('ifrs.leases.rou')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('ifrs.leases.interest')}
                  </th>
                  <th scope="col" className={HEAD}>
                    <span className="sr-only">{t('ifrs.leases.actions')}</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {props.rows.map(({ lease: l, figures: f }) => {
                  const edit = props.editable.includes(l.entity);
                  return (
                    <tr
                      key={rowKey(l)}
                      className="border-t border-border hover:bg-surface-2"
                      data-testid={`ifrs-lease-${l.code}`}
                    >
                      <td className="px-3 py-2 font-medium">{l.entity}</td>
                      <th scope="row" className="px-3 py-2 text-start font-normal">
                        <span className="font-medium">{l.code}</span>
                        <span className="ms-2 text-text-2">{l.label}</span>
                      </th>
                      <td className="px-3 py-2 tabular text-text-2">{shortDate(l.start)}</td>
                      <td className={CELL}>{l.months}</td>
                      <td className={CELL}>{money(l.paymentCents, unit)}</td>
                      <td className="px-3 py-2 text-text-2">
                        {t(`ifrs.frequency.${l.frequency}`)} ·{' '}
                        {t(l.advance ? 'ifrs.leases.advance' : 'ifrs.leases.arrears')}
                      </td>
                      <td className={`${CELL} text-text-2`}>{formatBps(l.rateBps)}</td>
                      <td className={CELL}>{f ? money(f.liabilityClosing, unit) : '—'}</td>
                      <td className={CELL}>{f ? money(f.rouClosing, unit) : '—'}</td>
                      <td className={`${CELL} text-text-2`}>{f ? money(f.interest, unit) : '—'}</td>
                      <td className="px-3 py-1 text-end whitespace-nowrap">
                        {edit ? (
                          <>
                            <Button
                              variant="ghost"
                              size="icon"
                              aria-label={t('ifrs.leases.edit', { code: l.code })}
                              onClick={() => props.onEdit(l)}
                              data-testid={`ifrs-lease-edit-${l.code}`}
                            >
                              <Pencil className="size-4" aria-hidden="true" />
                            </Button>
                            <Button
                              variant="ghost"
                              size="icon"
                              aria-label={t('ifrs.leases.delete', { code: l.code })}
                              onClick={() => props.onDelete(l)}
                              data-testid={`ifrs-lease-delete-${l.code}`}
                            >
                              <Trash2 className="size-4" aria-hidden="true" />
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
      </CardBody>
    </Card>
  );
}
