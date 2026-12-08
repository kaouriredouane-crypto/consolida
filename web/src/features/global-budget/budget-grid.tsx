import { ChevronDown, ChevronRight, Lock, Trash2 } from 'lucide-react';
import { Fragment, useState } from 'react';
import type { BudgetLine } from '@/backend/generated/BudgetLine';
import type { GlobalBudgetRow } from '@/backend/generated/GlobalBudgetRow';
import type { Phasing } from '@/backend/generated/Phasing';
import { Button } from '@/components/ui/button';
import { ScaledInput } from '@/features/pedagogy/hypotheses/scaled-input';
import { formatCents } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { MonthDetail } from './month-detail';
import type { Draft } from './use-draft';

const PHASINGS: Phasing[] = ['EVEN', 'PROFILE', 'MONTHLY'];
const sum = (v: number[]) => v.reduce((a, b) => a + b, 0);
const amount = (cents: number) => formatCents(cents, { decimals: false });

interface Props {
  draft: Draft;
  months: string[];
  disabled: boolean;
}

/** Totals of a group of rows: reference, locked, entered, budget. */
function totals(rows: GlobalBudgetRow[], lines: Record<string, BudgetLine>) {
  const reference = sum(rows.map((r) => sum(r.reference)));
  const locked = sum(rows.map((r) => sum(r.pedagogy) + sum(r.imported)));
  const entered = sum(rows.map((r) => lines[r.account]?.annual ?? 0));
  return { reference, locked, entered, total: locked + entered };
}

function TotalRow(props: { label: string; t: ReturnType<typeof totals>; strong?: boolean; testId: string }) {
  const cls = props.strong ? 'border-t-2 border-text font-semibold' : 'border-t border-border font-medium';
  return (
    <tr className={`bg-surface-2 ${cls}`} data-testid={props.testId}>
      <th scope="row" colSpan={2} className="px-3 py-2 text-start">
        {props.label}
      </th>
      <td className="px-3 py-2 text-end tabular">{amount(props.t.reference)}</td>
      <td className="px-3 py-2 text-end tabular">{amount(props.t.locked)}</td>
      <td className="px-3 py-2 text-end tabular">{amount(props.t.entered)}</td>
      <td />
      <td className="px-3 py-2 text-end tabular">{amount(props.t.total)}</td>
      <td />
    </tr>
  );
}

/** Accounts of classes 7 then 6, with the subtotals and the result. */
export function BudgetGrid({ draft, months, disabled }: Props) {
  const { t, tc, i18n } = useCodeT();
  const [open, setOpen] = useState<string | null>(null);
  const products = draft.rows.filter((r) => r.nature === 'PRODUIT');
  const charges = draft.rows.filter((r) => r.nature !== 'PRODUIT');
  const tp = totals(products, draft.lines);
  const tch = totals(charges, draft.lines);
  const result = {
    reference: tp.reference - tch.reference,
    locked: tp.locked - tch.locked,
    entered: tp.entered - tch.entered,
    total: tp.total - tch.total,
  };
  const label = (r: GlobalBudgetRow) => (i18n.language === 'en' ? r.labelEn : r.labelFr);

  const row = (r: GlobalBudgetRow) => {
    const line = draft.lines[r.account];
    const locked = sum(r.pedagogy) + sum(r.imported);
    const error = draft.errors[r.account];
    const expanded = open === r.account;
    return (
      <Fragment key={r.account}>
        <tr className="border-t border-border hover:bg-surface-2" data-testid={`gb-row-${r.account}`}>
          <td className="w-8 ps-2">
            <Button
              variant="ghost"
              size="icon"
              aria-expanded={expanded}
              aria-label={t('globalBudget.grid.months', { account: r.account })}
              onClick={() => setOpen(expanded ? null : r.account)}
            >
              {expanded ? <ChevronDown /> : <ChevronRight />}
            </Button>
          </td>
          <th scope="row" className="min-w-48 px-3 py-2 text-start font-normal">
            <span className="tabular text-text-3">{r.account}</span>{' '}
            <span className="text-text">{label(r)}</span>
          </th>
          <td className="px-3 py-2 text-end tabular text-text-2">{amount(sum(r.reference))}</td>
          <td className="px-3 py-2 text-end tabular text-text-2">
            {locked !== 0 ? (
              <span
                className="inline-flex items-center gap-1"
                title={t('globalBudget.grid.lockedHelp', {
                  pedagogy: amount(sum(r.pedagogy)),
                  imported: amount(sum(r.imported)),
                })}
              >
                <Lock className="size-3" aria-hidden="true" />
                {amount(locked)}
              </span>
            ) : (
              '—'
            )}
          </td>
          <td className="px-3 py-2 text-end">
            <ScaledInput
              value={line?.annual ?? 0}
              unit="money"
              negative
              label={`${t('globalBudget.grid.entry')} — ${r.account}`}
              disabled={disabled || line?.phasing === 'MONTHLY'}
              onChange={(v) => void draft.setAnnual(r.account, v)}
              className={error ? 'border-negative' : ''}
              testId={`gb-annual-${r.account}`}
            />
          </td>
          <td className="px-3 py-2">
            <select
              aria-label={`${t('globalBudget.grid.phasing')} — ${r.account}`}
              className="h-8 rounded-sm border border-border bg-surface px-2 text-small disabled:opacity-60"
              value={line?.phasing ?? 'EVEN'}
              disabled={disabled}
              data-testid={`gb-phasing-${r.account}`}
              onChange={(e) => void draft.setPhasing(r.account, e.target.value as Phasing)}
            >
              {PHASINGS.map((p) => (
                <option key={p} value={p}>
                  {tc(`globalBudget.phasing.${p}`)}
                </option>
              ))}
            </select>
          </td>
          <td className="px-3 py-2 text-end font-medium tabular" data-testid={`gb-total-${r.account}`}>
            {amount(locked + (line?.annual ?? 0))}
          </td>
          <td className="w-10 pe-2">
            {line && !disabled ? (
              <Button
                variant="ghost"
                size="icon"
                aria-label={t('globalBudget.grid.clear', { account: r.account })}
                onClick={() => draft.remove(r.account)}
              >
                <Trash2 />
              </Button>
            ) : null}
          </td>
        </tr>
        {error ? (
          <tr>
            <td />
            <td colSpan={7} role="alert" className="px-3 pb-2 text-small text-negative">
              {tc(error)}
            </td>
          </tr>
        ) : null}
        {expanded ? (
          <tr className="bg-surface-2">
            <td />
            <td colSpan={7} className="px-3">
              <MonthDetail
                row={r}
                line={line}
                months={months}
                disabled={disabled}
                onMonth={(i, v) => void draft.setMonth(r.account, i, v)}
              />
            </td>
          </tr>
        ) : null}
      </Fragment>
    );
  };

  const head = (k: string, end = true) => (
    <th scope="col" className={`px-3 py-2 font-medium ${end ? 'text-end' : 'text-start'}`}>
      {tc(`globalBudget.grid.${k}`)}
    </th>
  );
  return (
    <div className="overflow-x-auto rounded-md border border-border bg-surface shadow-card">
      <table className="w-full min-w-[56rem] text-small" data-testid="gb-grid">
        <caption className="sr-only">{t('globalBudget.grid.caption')}</caption>
        <thead className="text-caption text-text-3">
          <tr>
            <th scope="col" className="w-8" />
            {head('account', false)}
            {head('reference')}
            {head('locked')}
            {head('entry')}
            {head('phasing', false)}
            {head('total')}
            <th scope="col" className="w-10" />
          </tr>
        </thead>
        <tbody>
          {products.map(row)}
          <TotalRow label={t('globalBudget.grid.products')} t={tp} testId="gb-total-products" />
          {charges.map(row)}
          <TotalRow label={t('globalBudget.grid.charges')} t={tch} testId="gb-total-charges" />
          <TotalRow label={t('globalBudget.grid.result')} t={result} strong testId="gb-total-result" />
        </tbody>
      </table>
    </div>
  );
}
