import { Pencil, Plus, Trash2 } from 'lucide-react';
import type { Link } from '@/backend/generated/Link';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { money, shortDate } from '@/features/assets/format';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { linkLabel } from './format';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';
const START = 'px-3 py-2 text-start font-medium whitespace-nowrap';

/** Register of the holding links, with edit and delete for the structure roles. */
export function RegisterCard(props: {
  links: Link[];
  canEdit: boolean;
  onAdd: () => void;
  onEdit: (l: Link) => void;
  onDelete: (l: Link) => void;
}) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  return (
    <Card>
      <CardHeader
        title={t('statutory.register.title')}
        subtitle={props.canEdit ? t('statutory.register.subtitle') : t('statutory.register.readOnly')}
        action={
          props.canEdit ? (
            <Button variant="secondary" onClick={props.onAdd} data-testid="sc-register-add">
              <Plus className="size-4" aria-hidden="true" />
              {t('statutory.register.add')}
            </Button>
          ) : null
        }
      />
      <CardBody>
        {props.links.length === 0 ? (
          <p className="text-small text-text-2" data-testid="sc-register-empty">
            {t('statutory.register.empty')}
          </p>
        ) : (
          <div
            tabIndex={0}
            className="scroll-region overflow-x-auto rounded-md border border-border bg-surface"
          >
            <table className="w-full min-w-[60rem] text-small" data-testid="sc-register">
              <caption className="sr-only">{t('statutory.register.caption')}</caption>
              <thead className="text-caption text-text-3">
                <tr>
                  <th scope="col" className={START}>
                    {t('statutory.register.holder')}
                  </th>
                  <th scope="col" className={START}>
                    {t('statutory.register.subsidiary')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('statutory.register.interest')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('statutory.register.control')}
                  </th>
                  <th scope="col" className={START}>
                    {t('statutory.register.joint')}
                  </th>
                  <th scope="col" className={START}>
                    {t('statutory.register.acquired')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('statutory.register.cost')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('statutory.register.equity')}
                  </th>
                  <th scope="col" className={START}>
                    {t('statutory.register.years')}
                  </th>
                  {props.canEdit ? (
                    <th scope="col" className={HEAD}>
                      <span className="sr-only">{t('statutory.register.actions')}</span>
                    </th>
                  ) : null}
                </tr>
              </thead>
              <tbody>
                {props.links.map((l) => (
                  <tr
                    key={linkLabel(l)}
                    className="border-t border-border hover:bg-surface-2"
                    data-testid={`sc-register-${l.holder}-${l.subsidiary}`}
                  >
                    <th scope="row" className="px-3 py-2 text-start font-medium">
                      {l.holder}
                    </th>
                    <td className="px-3 py-2 font-medium">{l.subsidiary}</td>
                    <td className={CELL}>{formatBps(l.interestBps)}</td>
                    <td className={`${CELL} text-text-2`}>{formatBps(l.controlBps)}</td>
                    <td className="px-3 py-2 text-text-2">
                      {l.joint ? t('statutory.register.yes') : t('statutory.register.no')}
                    </td>
                    <td className="px-3 py-2 tabular text-text-2">{shortDate(l.acquired)}</td>
                    <td className={CELL}>{money(l.costCents, unit)}</td>
                    <td className={`${CELL} text-text-2`}>{money(l.equityCents, unit)}</td>
                    <td className="px-3 py-2 text-text-2">
                      {l.goodwillYears === 0
                        ? t('statutory.register.none')
                        : t('statutory.register.yearsValue', { count: l.goodwillYears })}
                    </td>
                    {props.canEdit ? (
                      <td className="px-3 py-1 text-end whitespace-nowrap">
                        <Button
                          variant="ghost"
                          size="icon"
                          aria-label={t('statutory.register.edit', { link: linkLabel(l) })}
                          onClick={() => props.onEdit(l)}
                          data-testid={`sc-edit-${l.holder}-${l.subsidiary}`}
                        >
                          <Pencil className="size-4" aria-hidden="true" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon"
                          aria-label={t('statutory.register.delete', { link: linkLabel(l) })}
                          onClick={() => props.onDelete(l)}
                          data-testid={`sc-delete-${l.holder}-${l.subsidiary}`}
                        >
                          <Trash2 className="size-4" aria-hidden="true" />
                        </Button>
                      </td>
                    ) : null}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </CardBody>
    </Card>
  );
}
