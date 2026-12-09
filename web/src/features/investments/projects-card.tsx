import { Pencil, Plus, Trash2 } from 'lucide-react';
import type { Investment } from '@/backend/generated/Investment';
import type { InvestmentRow } from '@/backend/generated/InvestmentRow';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { money, shortDate } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { monthLabel, percent } from './use-investments';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 font-medium whitespace-nowrap';

/** The planned investments: cost, VAT, payment schedule and depreciation of the year. */
export function ProjectsCard(props: {
  rows: InvestmentRow[];
  currency: string;
  year: number;
  canEdit: boolean;
  onAdd: () => void;
  onEdit: (i: Investment) => void;
  onDelete: (i: Investment) => void;
}) {
  const { t, locale } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const name = (i: Investment) => `${i.code} · ${i.label}`;
  const life = (i: Investment) =>
    i.method === 'NONE'
      ? '—'
      : i.lifeMonths % 12 === 0
        ? t('assets.register.years', { count: i.lifeMonths / 12 })
        : t('assets.register.months', { count: i.lifeMonths });
  return (
    <ChartFrame
      title={t('investments.projects.title')}
      subtitle={t('investments.projects.subtitle', { count: props.rows.length, currency: props.currency })}
      source={t('investments.projects.source')}
      figure={t('assets.figure', { n: 1 })}
      titleId="iv-projects-title"
    >
      {props.canEdit ? (
        <div className="mb-4 flex justify-end">
          <Button onClick={props.onAdd} data-testid="iv-add">
            <Plus aria-hidden="true" />
            {t('investments.projects.add')}
          </Button>
        </div>
      ) : null}
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full text-small" data-testid="iv-projects">
          <caption className="sr-only">{t('investments.projects.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className={`${HEAD} sticky start-0 bg-surface text-start`}>
                {t('investments.projects.project')}
              </th>
              <th scope="col" className={`${HEAD} text-start`}>
                {t('assets.register.account')}
              </th>
              <th scope="col" className={`${HEAD} text-start`}>
                {t('assets.register.inService')}
              </th>
              <th scope="col" className={`${HEAD} text-start`}>
                {t('assets.register.method')}
              </th>
              <th scope="col" className={`${HEAD} text-end`}>
                {t('investments.projects.cost')}
              </th>
              <th scope="col" className={`${HEAD} text-end`}>
                {t('investments.projects.vat')}
              </th>
              <th scope="col" className={`${HEAD} text-start`}>
                {t('investments.projects.payments')}
              </th>
              <th scope="col" className={`${HEAD} text-end`}>
                {t('investments.projects.dotation', { year: props.year })}
              </th>
              <th scope="col" className={`${HEAD} text-end`}>
                <span className="sr-only">{t('assets.register.actions')}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {props.rows.length === 0 ? (
              <tr>
                <td colSpan={9} className="px-3 py-6 text-center text-text-3" data-testid="iv-projects-empty">
                  {t('investments.projects.empty')}
                </td>
              </tr>
            ) : null}
            {props.rows.map((r) => {
              const i = r.investment;
              const vat = r.payments.reduce((s, p) => s + p.vat, 0);
              return (
                <tr
                  key={i.code}
                  className="border-t border-border align-top hover:bg-surface-2"
                  data-testid={`iv-project-${i.code}`}
                >
                  <th
                    scope="row"
                    className="sticky start-0 min-w-48 bg-surface px-3 py-2 text-start font-medium"
                  >
                    <span className="block">{i.label}</span>
                    <span className="block font-mono text-caption font-normal text-text-3">{i.code}</span>
                  </th>
                  <td className="px-3 py-2 font-mono">{i.account}</td>
                  <td className="px-3 py-2 tabular whitespace-nowrap">{shortDate(i.inService)}</td>
                  <td className="px-3 py-2 whitespace-nowrap">
                    {t(`assets.methods.${i.method}`)}
                    <span className="block text-caption text-text-3">{life(i)}</span>
                  </td>
                  <td className={`${CELL} font-medium`}>{money(i.cost, unit)}</td>
                  <td className={CELL}>
                    {money(vat, unit)}
                    <span className="block text-caption text-text-3">
                      {percent(r.vatBps, locale)}
                      {i.vatBps === null ? ` · ${t('investments.projects.entityRate')}` : ''}
                    </span>
                  </td>
                  <td className="px-3 py-2">
                    <ul className="flex flex-col gap-0.5 text-caption" data-testid={`iv-payments-${i.code}`}>
                      {r.payments.map((p) => (
                        <li key={p.period} className="flex justify-between gap-3 tabular whitespace-nowrap">
                          <span className="text-text-2">{monthLabel(p.period, locale)}</span>
                          <span>{money(p.net + p.vat, unit)}</span>
                        </li>
                      ))}
                    </ul>
                  </td>
                  <td className={CELL}>
                    {money(r.dotation, unit)}
                    <span className="block font-mono text-caption text-text-3">
                      {r.dotationAccount ?? ''}
                    </span>
                  </td>
                  <td className="px-2 py-1.5 text-end whitespace-nowrap">
                    {props.canEdit ? (
                      <>
                        <Button
                          variant="ghost"
                          size="icon"
                          className="size-8"
                          aria-label={t('investments.projects.edit', { project: name(i) })}
                          data-testid={`iv-edit-${i.code}`}
                          onClick={() => props.onEdit(i)}
                        >
                          <Pencil aria-hidden="true" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon"
                          className="size-8"
                          aria-label={t('investments.projects.delete', { project: name(i) })}
                          data-testid={`iv-delete-${i.code}`}
                          onClick={() => props.onDelete(i)}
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
    </ChartFrame>
  );
}
