import type { BridgeVpm } from '@/backend/generated/BridgeVpm';
import { VarianceText } from '@/components/ui/variance';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { formatAmount, formatQuantity, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

const Signed = ({ value, unit }: { value: number; unit: Unit }) => (
  <VarianceText favorable={value >= 0}>
    {value > 0 ? '+' : ''}
    {formatAmount(value, unit)}
  </VarianceText>
);

/** Volume, mix and price effects by account linked to a driver (EX-A03). */
export function VpmTable({ rows, labels, unit }: { rows: BridgeVpm[]; labels: Labels; unit: Unit }) {
  const { t } = useCodeT();
  const head = 'px-3 py-2 text-end caption-label text-text-3 whitespace-nowrap';
  const cell = 'px-3 py-2.5 text-end tabular whitespace-nowrap';
  return (
    <section className="rounded-md border border-border bg-surface shadow-card" aria-labelledby="vpm-title">
      <h2 id="vpm-title" className="px-5 pt-4 text-h3 font-semibold text-text sm:px-6">
        {t('bridge.vpmTitle')}
      </h2>
      <p className="px-5 pt-1 text-small text-text-2 sm:px-6">{t('bridge.vpmHint')}</p>
      <div className="mt-2 overflow-x-auto px-2 pb-3 sm:px-3">
        <table className="w-full min-w-[640px] text-body" data-testid="bridge-vpm">
          <thead>
            <tr className="border-b border-border">
              <th scope="col" className="px-3 py-2 text-start caption-label text-text-3">
                {t('common.account')}
              </th>
              <th scope="col" className={head}>
                {t('bridge.quantities')}
              </th>
              <th scope="col" className={head}>
                {t('analysis.effects.volume')}
              </th>
              <th scope="col" className={head}>
                {t('analysis.effects.mix')}
              </th>
              <th scope="col" className={head}>
                {t('analysis.effects.price')}
              </th>
              <th scope="col" className={head}>
                {t('common.variance')}
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={r.account} className="border-b border-border/60 last:border-0">
                <th scope="row" className="px-3 py-2.5 text-start font-medium text-text">
                  {labels.account(r.account)}
                </th>
                <td className={`${cell} text-text-2`}>
                  {formatQuantity(r.qtyReference)} → {formatQuantity(r.qtyCompare)}
                </td>
                <td className={cell}>
                  <Signed value={r.volume} unit={unit} />
                </td>
                <td className={cell}>
                  <Signed value={r.mix} unit={unit} />
                </td>
                <td className={cell}>
                  <Signed value={r.price} unit={unit} />
                </td>
                <td className={`${cell} font-semibold`}>
                  <Signed value={r.variance} unit={unit} />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}
