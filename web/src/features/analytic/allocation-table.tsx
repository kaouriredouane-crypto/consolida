import { AlertTriangle } from 'lucide-react';
import type { AnalyticAmounts } from '@/backend/generated/AnalyticAmounts';
import type { AnalyticRow } from '@/backend/generated/AnalyticRow';
import type { AnalyticView } from '@/backend/generated/AnalyticView';
import { formatCents } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

const amount = (cents: number) => (cents === 0 ? '—' : formatCents(cents, { decimals: false }));

function Cells({ a, strong }: { a: AnalyticAmounts; strong?: boolean }) {
  const cls = `px-3 py-2 text-end tabular ${strong ? 'font-semibold' : ''}`;
  return (
    <>
      <td className={cls}>{amount(a.cents)}</td>
      {a.parts.map((p, i) => (
        <td key={i} className={`${cls} text-text-2`}>
          {amount(p)}
        </td>
      ))}
      <td className={`${cls} bg-warning/5`}>{amount(a.kept)}</td>
    </>
  );
}

/** Amounts of the « Non réparti » BU, their allocation by BU and what stays. */
export function AllocationTable({ view }: { view: AnalyticView }) {
  const { t, i18n } = useCodeT();
  const label = (r: AnalyticRow) => (i18n.language === 'en' ? r.labelEn : r.labelFr);
  const products = view.rows.filter((r) => r.nature === 'PRODUIT');
  const charges = view.rows.filter((r) => r.nature !== 'PRODUIT');
  const row = (r: AnalyticRow) => (
    <tr
      key={`${r.account}|${r.sourceCode}`}
      className="border-t border-border hover:bg-surface-2"
      data-testid={`an-row-${r.sourceCode}`}
    >
      <th scope="row" className="min-w-56 px-3 py-2 text-start font-normal">
        <span className="tabular text-text-3">{r.account}</span> <span className="text-text">{label(r)}</span>
        {r.sourceCode !== r.account ? (
          <span className="block text-caption text-text-3">
            {t('analytic.table.subAccount', { code: r.sourceCode })}
          </span>
        ) : null}
      </th>
      <td className="px-3 py-2 text-text-2">
        {r.rule ? (
          <span className="inline-flex items-center gap-1">
            {r.emptyKey ? (
              <AlertTriangle className="size-3.5 text-warning" aria-label={t('analytic.table.emptyKey')} />
            ) : null}
            {r.rule}
          </span>
        ) : (
          <span className="text-text-3">{t('analytic.table.noRule')}</span>
        )}
      </td>
      <Cells a={r.amounts} />
    </tr>
  );
  const total = (text: string, a: AnalyticAmounts, testId: string) => (
    <tr className="border-t border-border bg-surface-2 font-medium" data-testid={testId}>
      <th scope="row" colSpan={2} className="px-3 py-2 text-start">
        {text}
      </th>
      <Cells a={a} strong />
    </tr>
  );
  return (
    <div className="overflow-x-auto rounded-md border border-border bg-surface shadow-card">
      <table className="w-full min-w-[48rem] text-small" data-testid="an-table">
        <caption className="sr-only">{t('analytic.table.caption', { bu: view.bu })}</caption>
        <thead className="text-caption text-text-3">
          <tr>
            <th scope="col" className="px-3 py-2 text-start font-medium">
              {t('analytic.table.account')}
            </th>
            <th scope="col" className="px-3 py-2 text-start font-medium">
              {t('analytic.table.rule')}
            </th>
            <th scope="col" className="px-3 py-2 text-end font-medium">
              {t('analytic.table.amount')}
            </th>
            {view.bus.map((b) => (
              <th key={b.code} scope="col" className="px-3 py-2 text-end font-medium" title={b.name}>
                {b.code}
              </th>
            ))}
            <th scope="col" className="bg-warning/5 px-3 py-2 text-end font-medium">
              {t('analytic.table.kept')}
            </th>
          </tr>
        </thead>
        <tbody>
          {products.map(row)}
          {products.length > 0
            ? total(t('analytic.table.products'), view.products, 'an-total-products')
            : null}
          {charges.map(row)}
          {charges.length > 0 ? total(t('analytic.table.charges'), view.charges, 'an-total-charges') : null}
        </tbody>
      </table>
    </div>
  );
}
