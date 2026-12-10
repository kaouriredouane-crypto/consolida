import { Pencil, Plus, ShieldCheck, Trash2 } from 'lucide-react';
import type { Employee } from '@/backend/generated/Employee';
import type { StaffCount } from '@/backend/generated/StaffCount';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { money, shortDate } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { rowKey } from './format';

const START = 'px-3 py-2 text-start font-medium whitespace-nowrap';

/**
 * Staff census of IAS 19: codes only, never names. Dates and salaries are
 * personal data, shown to the salary roles only (loi 09-08); the others
 * see the headcount per entity.
 */
export function StaffCard(props: {
  employees: Employee[];
  staff: StaffCount[];
  canEdit: boolean;
  onAdd: () => void;
  onEdit: (e: Employee) => void;
  onDelete: (e: Employee) => void;
}) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  if (!props.canEdit)
    return (
      <Card>
        <CardHeader title={t('ifrs.staff.title')} subtitle={t('ifrs.staff.restricted')} />
        <CardBody>
          <ul className="grid grid-cols-2 gap-3 sm:grid-cols-4" data-testid="ifrs-staff-counts">
            {props.staff.map((c) => (
              <li key={c.entity} className="rounded-md border border-border bg-surface px-3 py-2">
                <span className="caption-label text-text-3">{c.entity}</span>
                <p className="text-h3 font-semibold tabular">{t('ifrs.staff.count', { count: c.count })}</p>
              </li>
            ))}
          </ul>
          {props.staff.length === 0 ? (
            <p className="text-small text-text-2">{t('ifrs.staff.empty')}</p>
          ) : null}
        </CardBody>
      </Card>
    );
  return (
    <Card>
      <CardHeader
        title={t('ifrs.staff.title')}
        subtitle={t('ifrs.staff.subtitle')}
        action={
          <Button variant="secondary" onClick={props.onAdd} data-testid="ifrs-employee-add">
            <Plus className="size-4" aria-hidden="true" />
            {t('ifrs.staff.add')}
          </Button>
        }
      />
      <CardBody>
        <p className="mb-3 flex items-center gap-2 text-caption text-text-3">
          <ShieldCheck className="size-4" aria-hidden="true" />
          {t('ifrs.staff.privacy')}
        </p>
        {props.employees.length === 0 ? (
          <p className="text-small text-text-2" data-testid="ifrs-staff-empty">
            {t('ifrs.staff.empty')}
          </p>
        ) : (
          <div
            tabIndex={0}
            className="scroll-region max-h-[32rem] overflow-auto rounded-md border border-border bg-surface"
          >
            <table className="w-full min-w-[40rem] text-small" data-testid="ifrs-staff">
              <caption className="sr-only">{t('ifrs.staff.caption')}</caption>
              <thead className="sticky top-0 bg-surface text-caption text-text-3">
                <tr>
                  <th scope="col" className={START}>
                    {t('ifrs.staff.entity')}
                  </th>
                  <th scope="col" className={START}>
                    {t('ifrs.staff.code')}
                  </th>
                  <th scope="col" className={START}>
                    {t('ifrs.staff.birth')}
                  </th>
                  <th scope="col" className={START}>
                    {t('ifrs.staff.hire')}
                  </th>
                  <th scope="col" className="px-3 py-2 text-end font-medium whitespace-nowrap">
                    {t('ifrs.staff.salary')}
                  </th>
                  <th scope="col" className="px-3 py-2">
                    <span className="sr-only">{t('ifrs.staff.actions')}</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {props.employees.map((e) => (
                  <tr
                    key={rowKey(e)}
                    className="border-t border-border hover:bg-surface-2"
                    data-testid={`ifrs-employee-${e.code}`}
                  >
                    <td className="px-3 py-2 font-medium">{e.entity}</td>
                    <th scope="row" className="px-3 py-2 text-start font-medium">
                      {e.code}
                    </th>
                    <td className="px-3 py-2 tabular text-text-2">{shortDate(e.birth)}</td>
                    <td className="px-3 py-2 tabular text-text-2">{shortDate(e.hire)}</td>
                    <td className="px-3 py-2 text-end tabular">{money(e.salaryCents, unit)}</td>
                    <td className="px-3 py-1 text-end whitespace-nowrap">
                      <Button
                        variant="ghost"
                        size="icon"
                        aria-label={t('ifrs.staff.edit', { code: e.code })}
                        onClick={() => props.onEdit(e)}
                        data-testid={`ifrs-employee-edit-${e.code}`}
                      >
                        <Pencil className="size-4" aria-hidden="true" />
                      </Button>
                      <Button
                        variant="ghost"
                        size="icon"
                        aria-label={t('ifrs.staff.delete', { code: e.code })}
                        onClick={() => props.onDelete(e)}
                        data-testid={`ifrs-employee-delete-${e.code}`}
                      >
                        <Trash2 className="size-4" aria-hidden="true" />
                      </Button>
                    </td>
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
