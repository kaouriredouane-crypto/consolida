import type { AssetRubric } from '@/backend/generated/AssetRubric';
import type { AssetsView } from '@/backend/generated/AssetsView';
import { ChartFrame } from '@/components/ui/chart-frame';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { money, shortDate } from './format';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const COLUMNS = [
  'grossOpening',
  'acquisitions',
  'disposals',
  'grossClosing',
  'depOpening',
  'dotations',
  'reversals',
  'depClosing',
  'net',
] as const;

/** Tableau des immobilisations: movements of each rubric over the fiscal year. */
export function RubricsTable({ view, currency }: { view: AssetsView; currency: string }) {
  const { t, i18n } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const label = (r: AssetRubric) => (i18n.language === 'en' ? r.labelEn : r.labelFr);
  const row = (r: AssetRubric, total: boolean) => (
    <tr
      key={r.rubric}
      className={`border-t ${total ? 'border-rule-strong font-semibold' : 'border-border'} hover:bg-surface-2`}
      data-testid={`as-rubric-${r.rubric}`}
    >
      <th scope="row" className="sticky start-0 min-w-48 bg-surface px-3 py-2 text-start font-medium">
        {total ? (
          t('assets.table.total')
        ) : (
          <>
            <span className="me-2 font-mono text-caption text-text-3">{r.rubric}</span>
            {label(r)}
          </>
        )}
      </th>
      {COLUMNS.map((c) => (
        <td key={c} className={`${CELL} ${c === 'grossClosing' || c === 'depClosing' ? 'font-medium' : ''}`}>
          {money(r[c], unit)}
        </td>
      ))}
    </tr>
  );
  return (
    <ChartFrame
      title={t('assets.table.title')}
      subtitle={t('assets.table.subtitle', {
        year: String(view.fiscalYear),
        closing: shortDate(view.closing),
        currency,
      })}
      source={t('assets.table.source')}
      figure={t('assets.figure', { n: 1 })}
      titleId="as-table-title"
    >
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full text-small" data-testid="as-table">
          <caption className="sr-only">{t('assets.table.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="sticky start-0 bg-surface px-3 py-2 text-start font-medium">
                {t('assets.table.rubric')}
              </th>
              {COLUMNS.map((c) => (
                <th key={c} scope="col" className="px-3 py-2 text-end font-medium">
                  {t(`assets.table.${c}`)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {view.rubrics.map((r) => row(r, false))}
            {row(view.total, true)}
          </tbody>
        </table>
      </div>
    </ChartFrame>
  );
}
