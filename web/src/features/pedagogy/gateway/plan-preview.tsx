import { TriangleAlert } from 'lucide-react';
import type { GatewayView } from '@/backend/generated/GatewayView';
import { formatCents, formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/** Totals the engine will publish, by category and account (EX-PE80). */
export function PlanPreview({ view, dirty }: { view: GatewayView; dirty: boolean }) {
  const { t, tc, locale } = useCodeT();
  const totals = view.plan.totals.filter((x) => x.cents !== 0);
  const charges = totals.filter((x) => x.category !== 'REVENUE').reduce((s, x) => s + x.cents, 0);
  const revenue = totals.filter((x) => x.category === 'REVENUE').reduce((s, x) => s + x.cents, 0);
  return (
    <div className="flex flex-col gap-4" data-testid="gateway-preview">
      {dirty ? (
        <p className="rounded-sm bg-surface-2 px-3 py-2 text-small text-text-2" data-testid="gateway-dirty">
          {t('pedagogy.bridge.dirty')}
        </p>
      ) : null}
      <div tabIndex={0} className="scroll-region overflow-x-auto">
        <table className="w-full text-small" data-testid="gateway-totals">
          <thead className="text-caption uppercase tracking-wide text-text-3">
            <tr>
              <th className="py-2 pr-3 text-left font-medium">{t('pedagogy.bridge.category')}</th>
              <th className="py-2 px-3 text-left font-medium">{t('pedagogy.bridge.account')}</th>
              <th className="py-2 pl-3 text-right font-medium">{t('pedagogy.bridge.amount')}</th>
            </tr>
          </thead>
          <tbody>
            {totals.map((x) => (
              <tr key={x.category} className="border-t border-border" data-category={x.category}>
                <td className="py-2 pr-3">{tc(`pedagogy.bridge.categories.${x.category}`)}</td>
                <td className="py-2 px-3 tabular text-text-2">
                  {x.account ?? <span className="text-warning-text">{t('pedagogy.bridge.unmapped')}</span>}
                </td>
                <td className="py-2 pl-3 text-right tabular">
                  {formatCents(x.cents)}
                  {x.unspread ? (
                    <span className="block text-caption text-warning-text">
                      {t('pedagogy.bridge.unspreadAmount', { amount: formatCents(x.unspread) })}
                    </span>
                  ) : null}
                </td>
              </tr>
            ))}
          </tbody>
          <tfoot className="border-t-2 border-border font-medium">
            <tr>
              <td className="py-2 pr-3" colSpan={2}>
                {t('pedagogy.bridge.totalCharges')}
              </td>
              <td className="py-2 pl-3 text-right tabular" data-testid="gateway-total-charges">
                {formatCents(charges)}
              </td>
            </tr>
            {revenue ? (
              <tr>
                <td className="py-1 pr-3" colSpan={2}>
                  {t('pedagogy.bridge.totalRevenue')}
                </td>
                <td className="py-1 pl-3 text-right tabular">{formatCents(revenue)}</td>
              </tr>
            ) : null}
          </tfoot>
        </table>
      </div>
      {view.range ? (
        <p className="text-caption text-text-3">
          {t('pedagogy.bridge.range', {
            from: formatPeriod(view.range[0], locale),
            to: formatPeriod(view.range[1], locale),
          })}
        </p>
      ) : null}
      {view.outside.length > 0 && !view.blocking.includes('outsideYear') ? (
        <p className="flex gap-2 text-small text-warning-text" data-testid="gateway-outside">
          <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
          {t('pedagogy.bridge.outside', {
            months: view.outside.map((m) => formatPeriod(m, locale, 'short')).join(', '),
            amount: formatCents(view.outsideCents),
          })}
        </p>
      ) : null}
      {view.blocking.length > 0 ? (
        <ul className="flex flex-col gap-1.5" data-testid="gateway-blocking">
          {view.blocking.map((b) => (
            <li key={b} className="flex gap-2 text-small text-negative" data-key={b}>
              <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
              {tc(`pedagogy.bridge.blocking.${b}`)}
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}
