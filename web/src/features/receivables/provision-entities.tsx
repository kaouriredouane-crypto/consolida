import type { ProvisionEntity } from '@/backend/generated/ProvisionEntity';
import type { ProvisionView } from '@/backend/generated/ProvisionView';
import { ChartFrame } from '@/components/ui/chart-frame';
import { StatusChip } from '@/components/ui/status-chip';
import { money } from '@/features/assets/format';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

type Amounts = Pick<ProvisionEntity, 'base' | 'proposed' | 'booked' | 'adjustment'>;

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';

/** Allowance (6196), reversal (7196) or nothing to book, from the sign the core returns. */
function Entry({ adjustment }: { adjustment: number }) {
  const { t } = useCodeT();
  if (adjustment === 0) return <StatusChip tone="neutral">{t('receivables.provision.none')}</StatusChip>;
  return adjustment > 0 ? (
    <StatusChip tone="warning">{t('receivables.provision.allowance')}</StatusChip>
  ) : (
    <StatusChip tone="positive">{t('receivables.provision.reversal')}</StatusChip>
  );
}

/** Proposed provisions against those of the balance (3942), per entity; nothing is booked. */
export function ProvisionEntities({ view, currency }: { view: ProvisionView; currency: string }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const row = (key: string, label: string, e: Amounts, vat: number | null, total = false) => (
    <tr
      key={key}
      className={`border-t border-border ${total ? 'font-semibold' : ''}`}
      data-testid={`rc-prov-entity-${key}`}
    >
      <th
        scope="row"
        className="sticky start-0 bg-surface px-3 py-2 text-start font-medium whitespace-nowrap"
      >
        {label}
      </th>
      <td className={`${CELL} text-text-2`}>{vat === null ? '' : formatBps(vat)}</td>
      <td className={CELL}>{money(e.base, unit)}</td>
      <td className={CELL}>{money(e.proposed, unit)}</td>
      <td className={CELL}>{money(e.booked, unit)}</td>
      <td className={`${CELL} ${e.adjustment !== 0 ? 'font-medium' : 'text-text-3'}`}>
        {money(e.adjustment, unit)}
      </td>
      <td className="px-3 py-2 text-end">
        <Entry adjustment={e.adjustment} />
      </td>
    </tr>
  );
  return (
    <ChartFrame
      title={t('receivables.provision.entitiesTitle')}
      subtitle={t('receivables.provision.entitiesSubtitle', { currency })}
      source={t('receivables.provision.entitiesSource')}
      figure={t('receivables.figure', { n: 8 })}
      titleId="rc-prov-entities-title"
    >
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full text-small" data-testid="rc-prov-entities">
          <caption className="sr-only">{t('receivables.provision.entitiesTitle')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="sticky start-0 bg-surface px-3 py-2 text-start font-medium">
                {t('receivables.aging.entity')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.provision.vat')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.provision.base')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.provision.proposed')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.provision.booked')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.provision.adjustment')}
              </th>
              <th scope="col" className={HEAD}>
                {t('receivables.provision.entry')}
              </th>
            </tr>
          </thead>
          <tbody>
            {view.entities.map((e) => row(e.entity, `${e.entity} · ${e.name}`, e, e.vatBps))}
            {view.entities.length > 1 ? row('total', t('receivables.aging.total'), view, null, true) : null}
          </tbody>
        </table>
      </div>
    </ChartFrame>
  );
}
