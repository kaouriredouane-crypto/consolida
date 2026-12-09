import { CalendarClock, Pencil, Plus, Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { Asset } from '@/backend/generated/Asset';
import type { AssetRow } from '@/backend/generated/AssetRow';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { Input } from '@/components/ui/field';
import { StatusChip } from '@/components/ui/status-chip';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { money, shortDate } from './format';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 font-medium whitespace-nowrap';

/** The register: one line per asset, with its plan, edit and delete actions. */
export function RegisterCard(props: {
  rows: AssetRow[];
  currency: string;
  canAdd: boolean;
  onAdd: () => void;
  onEdit: (asset: Asset) => void;
  onDelete: (asset: Asset) => void;
  onPlan: (asset: Asset) => void;
}) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const [query, setQuery] = useState('');
  const q = query.trim().toLowerCase();
  const rows = q
    ? props.rows.filter((r) =>
        [r.asset.code, r.asset.label, r.asset.account, r.asset.entity].some((s) =>
          s.toLowerCase().includes(q),
        ),
      )
    : props.rows;
  const life = (a: Asset) =>
    a.method === 'NONE'
      ? '—'
      : a.lifeMonths % 12 === 0
        ? t('assets.register.years', { count: a.lifeMonths / 12 })
        : t('assets.register.months', { count: a.lifeMonths });
  const name = (a: Asset) => `${a.code} · ${a.label}`;
  return (
    <ChartFrame
      title={t('assets.register.title')}
      subtitle={t('assets.register.subtitle', { count: props.rows.length, currency: props.currency })}
      source={t('assets.register.source')}
      figure={t('assets.figure', { n: 3 })}
      titleId="as-register-title"
    >
      <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
        <Input
          type="search"
          value={query}
          placeholder={t('assets.register.search')}
          aria-label={t('assets.register.search')}
          className="max-w-72"
          data-testid="as-search"
          onChange={(e) => setQuery(e.target.value)}
        />
        {props.canAdd ? (
          <Button onClick={props.onAdd} data-testid="as-add">
            <Plus aria-hidden="true" />
            {t('assets.register.add')}
          </Button>
        ) : null}
      </div>
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full text-small" data-testid="as-register">
          <caption className="sr-only">{t('assets.register.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className={`${HEAD} sticky start-0 bg-surface text-start`}>
                {t('assets.register.asset')}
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
                {t('assets.register.cost')}
              </th>
              <th scope="col" className={`${HEAD} text-end`}>
                {t('assets.register.dotation')}
              </th>
              <th scope="col" className={`${HEAD} text-end`}>
                {t('assets.register.depClosing')}
              </th>
              <th scope="col" className={`${HEAD} text-end`}>
                {t('assets.register.net')}
              </th>
              <th scope="col" className={`${HEAD} text-end`}>
                <span className="sr-only">{t('assets.register.actions')}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.length === 0 ? (
              <tr>
                <td colSpan={9} className="px-3 py-6 text-center text-text-3" data-testid="as-register-empty">
                  {props.rows.length === 0 ? t('assets.register.empty') : t('assets.register.noMatch')}
                </td>
              </tr>
            ) : null}
            {rows.map((r) => {
              const a = r.asset;
              return (
                <tr
                  key={`${a.entity}|${a.code}`}
                  className="border-t border-border hover:bg-surface-2"
                  data-testid={`as-asset-${a.entity}-${a.code}`}
                >
                  <th
                    scope="row"
                    className="sticky start-0 min-w-48 bg-surface px-3 py-2 text-start font-medium"
                  >
                    <span className="block">{a.label}</span>
                    <span className="block text-caption font-normal text-text-3">
                      <span className="font-mono">{a.code}</span> · {a.entity}
                      {r.disposed ? (
                        <StatusChip tone="neutral" className="ms-2">
                          {t('assets.register.disposed', { date: shortDate(a.disposalDate) })}
                        </StatusChip>
                      ) : null}
                    </span>
                  </th>
                  <td className="px-3 py-2 font-mono">{a.account}</td>
                  <td className="px-3 py-2 tabular whitespace-nowrap">{shortDate(a.inService)}</td>
                  <td className="px-3 py-2 whitespace-nowrap">
                    {t(`assets.methods.${a.method}`)}
                    <span className="block text-caption text-text-3">{life(a)}</span>
                  </td>
                  <td className={CELL}>{money(a.cost, unit)}</td>
                  <td className={CELL}>{money(r.dotation, unit)}</td>
                  <td className={CELL}>{money(r.depClosing, unit)}</td>
                  <td className={`${CELL} font-medium`}>
                    {money(r.net, unit)}
                    {r.disposalGain !== null ? (
                      <span
                        className={`block text-caption font-normal ${r.disposalGain < 0 ? 'text-negative-text' : 'text-positive-text'}`}
                      >
                        {t('assets.register.gain', { amount: money(r.disposalGain, unit) })}
                      </span>
                    ) : null}
                  </td>
                  <td className="px-2 py-1.5 text-end whitespace-nowrap">
                    <Button
                      variant="ghost"
                      size="icon"
                      className="size-8"
                      aria-label={t('assets.register.plan', { asset: name(a) })}
                      data-testid={`as-plan-${a.entity}-${a.code}`}
                      onClick={() => props.onPlan(a)}
                    >
                      <CalendarClock aria-hidden="true" />
                    </Button>
                    {r.canEdit ? (
                      <>
                        <Button
                          variant="ghost"
                          size="icon"
                          className="size-8"
                          aria-label={t('assets.register.edit', { asset: name(a) })}
                          data-testid={`as-edit-${a.entity}-${a.code}`}
                          onClick={() => props.onEdit(a)}
                        >
                          <Pencil aria-hidden="true" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon"
                          className="size-8"
                          aria-label={t('assets.register.delete', { asset: name(a) })}
                          data-testid={`as-delete-${a.entity}-${a.code}`}
                          onClick={() => props.onDelete(a)}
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
