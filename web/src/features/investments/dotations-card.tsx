import { Fragment } from 'react';
import type { InvestmentDotation } from '@/backend/generated/InvestmentDotation';
import type { InvestmentsView } from '@/backend/generated/InvestmentsView';
import { ChartFrame } from '@/components/ui/chart-frame';
import { money } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { monthLabel } from './use-investments';

const CELL = 'px-2 py-1.5 text-end tabular whitespace-nowrap';
const sum = (v: number[]) => v.reduce((s, x) => s + x, 0);

type Kind = 'register' | 'projects' | 'planned' | 'published';

/** Planned depreciation month by month (register + projects) and what the version holds. */
export function DotationsCard({ view, currency }: { view: InvestmentsView; currency: string }) {
  const { t, tc, locale } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const values = (d: InvestmentDotation, k: Kind) =>
    k === 'planned' ? d.register.map((r, i) => r + (d.projects[i] ?? 0)) : d[k];
  const kinds: Kind[] = ['register', 'projects', 'planned', 'published'];
  const label = (d: InvestmentDotation) => tc(`assets.dotationAccounts.${d.account}`);
  return (
    <ChartFrame
      title={t('investments.dotations.title')}
      subtitle={t('investments.dotations.subtitle', { currency })}
      source={t('investments.dotations.source', { bu: view.bu })}
      figure={t('assets.figure', { n: 2 })}
      titleId="iv-dotations-title"
    >
      {view.dotations.length === 0 ? (
        <p className="py-6 text-center text-small text-text-3" data-testid="iv-dotations-empty">
          {t('investments.dotations.empty')}
        </p>
      ) : (
        <div
          tabIndex={0}
          className="scroll-region overflow-x-auto rounded-md border border-border bg-surface"
        >
          <table className="w-full text-small" data-testid="iv-dotations">
            <caption className="sr-only">{t('investments.dotations.title')}</caption>
            <thead className="text-caption text-text-3">
              <tr>
                <th scope="col" className="sticky start-0 bg-surface px-3 py-2 text-start font-medium">
                  {t('investments.dotations.account')}
                </th>
                {view.months.map((m) => (
                  <th key={m} scope="col" className="px-2 py-2 text-end font-medium whitespace-nowrap">
                    {monthLabel(m, locale)}
                  </th>
                ))}
                <th scope="col" className="px-3 py-2 text-end font-medium">
                  {t('investments.dotations.total')}
                </th>
              </tr>
            </thead>
            <tbody>
              {view.dotations.map((d) => (
                <Fragment key={d.account}>
                  <tr className="border-t border-rule-strong">
                    <th
                      scope="rowgroup"
                      colSpan={view.months.length + 2}
                      className="sticky start-0 bg-surface px-3 pt-3 pb-1 text-start font-semibold"
                    >
                      <span className="font-mono">{d.account}</span> · {label(d)}
                    </th>
                  </tr>
                  {kinds.map((k) => {
                    const v = values(d, k);
                    const strong = k === 'planned';
                    return (
                      <tr
                        key={k}
                        className={strong ? 'bg-surface-2 font-medium' : ''}
                        data-testid={`iv-dot-${d.account}-${k}`}
                      >
                        <th
                          scope="row"
                          className={`sticky start-0 px-3 py-1.5 ps-6 text-start font-normal whitespace-nowrap ${strong ? 'bg-surface-2 font-medium' : 'bg-surface text-text-2'}`}
                        >
                          {t(`investments.dotations.${k}`)}
                        </th>
                        {v.map((x, i) => (
                          <td key={view.months[i]} className={CELL}>
                            {money(x, unit)}
                          </td>
                        ))}
                        <td
                          className={`${CELL} px-3 font-medium`}
                          data-testid={`iv-dot-${d.account}-${k}-total`}
                        >
                          {money(sum(v), unit)}
                        </td>
                      </tr>
                    );
                  })}
                </Fragment>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </ChartFrame>
  );
}
