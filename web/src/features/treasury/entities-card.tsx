import type { TreasuryEntity } from '@/backend/generated/TreasuryEntity';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatAmount, formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import type { TreasuryTarget } from './amounts-card';
import { formatDays } from './format';
import { VatInput } from './vat-input';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const DELAYS = ['dso', 'dpo', 'dio', 'cycle', 'wcrDays'] as const;

/** Indicators of each entity on its own balance, before eliminations. */
export function EntitiesCard(props: {
  entities: TreasuryEntity[];
  period: string;
  currency: string;
  canEdit: boolean;
  onDrill: (t: TreasuryTarget) => void;
}) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const drillable = (e: TreasuryEntity, key: 'receivables' | 'payables', cents: number) => {
    if (cents === 0) return '—';
    const label = `${tc(`treasury.amounts.${key}`)} · ${e.name}`;
    return (
      <button
        type="button"
        className="rounded-sm underline-offset-2 hover:underline focus-visible:outline-2 focus-visible:outline-accent"
        onClick={() => props.onDrill({ key, entity: e.entity, label })}
      >
        {formatAmount(cents, unit)}
      </button>
    );
  };
  return (
    <ChartFrame
      title={t('treasury.entitiesCard.title')}
      subtitle={t('treasury.entitiesCard.subtitle', { period: props.period, currency: props.currency })}
      source={t('treasury.entitiesCard.source')}
      figure={t('treasury.figure', { n: 3 })}
      titleId="tr-entities-title"
    >
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full min-w-[60rem] text-small" data-testid="tr-entities">
          <caption className="sr-only">{t('treasury.entitiesCard.title')}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="px-3 py-2 text-start font-medium">
                {t('treasury.entitiesCard.entity')}
              </th>
              <th scope="col" className="px-3 py-2 text-end font-medium">
                {t('treasury.entitiesCard.vat')}
              </th>
              <th scope="col" className="px-3 py-2 text-end font-medium">
                {t('treasury.entitiesCard.days')}
              </th>
              {DELAYS.map((k) => (
                <th key={k} scope="col" className="px-3 py-2 text-end font-medium">
                  {tc(`treasury.short.${k}`)}
                </th>
              ))}
              <th scope="col" className="px-3 py-2 text-end font-medium">
                {t('treasury.amounts.receivables')}
              </th>
              <th scope="col" className="px-3 py-2 text-end font-medium">
                {t('treasury.amounts.payables')}
              </th>
              <th scope="col" className="px-3 py-2 text-end font-medium">
                {t('treasury.amounts.netCash')}
              </th>
            </tr>
          </thead>
          <tbody>
            {props.entities.map((e) => (
              <tr
                key={e.entity}
                className="border-t border-border hover:bg-surface-2"
                data-testid={`tr-entity-${e.entity}`}
              >
                <th scope="row" className="min-w-48 px-3 py-2 text-start font-medium">
                  {e.name}
                  <span className="ms-2 text-caption text-text-3">{e.entity}</span>
                </th>
                <td className={CELL}>
                  {props.canEdit ? (
                    <VatInput
                      key={`${e.entity}-${e.vatBps}`}
                      entity={e.entity}
                      name={e.name}
                      vatBps={e.vatBps}
                    />
                  ) : (
                    formatBps(e.vatBps)
                  )}
                </td>
                <td className={`${CELL} text-text-2`}>{e.days}</td>
                {DELAYS.map((k) => (
                  <td key={k} className={CELL}>
                    {formatDays(tc, e[k])}
                  </td>
                ))}
                <td className={CELL}>{drillable(e, 'receivables', e.receivables)}</td>
                <td className={CELL}>{drillable(e, 'payables', e.payables)}</td>
                <td className={CELL}>{e.netCash === 0 ? '—' : formatAmount(e.netCash, unit)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </ChartFrame>
  );
}
