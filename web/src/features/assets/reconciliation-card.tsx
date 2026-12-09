import type { AssetsView } from '@/backend/generated/AssetsView';
import { ChartFrame } from '@/components/ui/chart-frame';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { money } from './format';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium';

/** Register against the balance at the closing, and the depreciation expense. */
export function ReconciliationCard({ view, currency }: { view: AssetsView; currency: string }) {
  const { t, tc, i18n } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const gap = (cents: number) => (
    <td className={`${CELL} ${cents !== 0 ? 'font-medium text-warning-text' : 'text-text-3'}`}>
      {money(cents, unit)}
    </td>
  );
  const rows = [...view.rubrics, view.total];
  return (
    <ChartFrame
      title={t('assets.reco.title')}
      subtitle={t('assets.reco.subtitle', { currency })}
      source={t('assets.reco.source', { version: view.version, period: view.period ?? '—' })}
      figure={t('assets.figure', { n: 2 })}
      titleId="as-reco-title"
    >
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full text-small" data-testid="as-reco">
          <caption className="sr-only">{t('assets.reco.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="sticky start-0 bg-surface px-3 py-2 text-start font-medium">
                {t('assets.table.rubric')}
              </th>
              <th scope="col" className={HEAD}>
                {t('assets.reco.grossRegister')}
              </th>
              <th scope="col" className={HEAD}>
                {t('assets.reco.grossBalance')}
              </th>
              <th scope="col" className={HEAD}>
                {t('assets.reco.gap')}
              </th>
              <th scope="col" className={`${HEAD} border-s border-border`}>
                {t('assets.reco.depRegister')}
              </th>
              <th scope="col" className={HEAD}>
                {t('assets.reco.depBalance')}
              </th>
              <th scope="col" className={HEAD}>
                {t('assets.reco.gap')}
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => {
              const total = r.rubric === 'total';
              return (
                <tr
                  key={r.rubric}
                  className={`border-t ${total ? 'border-rule-strong font-semibold' : 'border-border'}`}
                  data-testid={`as-reco-${r.rubric}`}
                >
                  <th
                    scope="row"
                    className="sticky start-0 min-w-48 bg-surface px-3 py-2 text-start font-medium"
                  >
                    {total
                      ? t('assets.table.total')
                      : `${r.rubric} · ${i18n.language === 'en' ? r.labelEn : r.labelFr}`}
                  </th>
                  <td className={CELL}>{money(r.grossClosing, unit)}</td>
                  <td className={CELL}>{money(r.balanceGross, unit)}</td>
                  {gap(r.grossGap)}
                  <td className={`${CELL} border-s border-border`}>{money(r.depClosing, unit)}</td>
                  <td className={CELL}>{money(r.balanceDep, unit)}</td>
                  {gap(r.depGap)}
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      {view.dotations.length > 0 ? (
        <div className="mt-4 overflow-x-auto rounded-md border border-border bg-surface">
          <table className="w-full text-small" data-testid="as-dotations">
            <caption className="px-3 pt-3 text-start caption-label text-text-2">
              {t('assets.reco.dotationsTitle', { year: String(view.fiscalYear) })}
            </caption>
            <thead className="text-caption text-text-3">
              <tr>
                <th scope="col" className="px-3 py-2 text-start font-medium">
                  {t('assets.reco.account')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('assets.reco.register')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('assets.reco.balance')}
                </th>
                <th scope="col" className={HEAD}>
                  {t('assets.reco.gap')}
                </th>
              </tr>
            </thead>
            <tbody>
              {view.dotations.map((d) => (
                <tr
                  key={d.account}
                  className="border-t border-border"
                  data-testid={`as-dotation-${d.account}`}
                >
                  <th scope="row" className="px-3 py-2 text-start font-medium">
                    <span className="me-2 font-mono text-caption text-text-3">{d.account}</span>
                    {tc(`assets.dotationAccounts.${d.account}`)}
                  </th>
                  <td className={CELL}>{money(d.register, unit)}</td>
                  <td className={CELL}>{money(d.balance, unit)}</td>
                  {gap(d.gap)}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : null}
    </ChartFrame>
  );
}
