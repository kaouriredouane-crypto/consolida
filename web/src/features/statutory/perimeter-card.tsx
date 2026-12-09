import type { StatutoryView } from '@/backend/generated/StatutoryView';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { StatusChip } from '@/components/ui/status-chip';
import { money } from '@/features/assets/format';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { methodTone } from './format';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const HEAD = 'px-3 py-2 text-end font-medium whitespace-nowrap';
const START = 'px-3 py-2 text-start font-medium whitespace-nowrap';

/** Perimeter (method and percentages of each entity) and reconciliation of the shares. */
export function PerimeterCard({ view }: { view: StatutoryView }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const name = (code: string) => view.entities.find((e) => e.code === code)?.name ?? code;
  return (
    <>
      <Card>
        <CardHeader
          title={t('statutory.perimeter.title')}
          subtitle={t('statutory.perimeter.subtitle', { period: view.period ?? '—' })}
        />
        <CardBody>
          <div
            tabIndex={0}
            className="scroll-region overflow-x-auto rounded-md border border-border bg-surface"
          >
            <table className="w-full min-w-[48rem] text-small" data-testid="sc-perimeter">
              <caption className="sr-only">{t('statutory.perimeter.caption')}</caption>
              <thead className="text-caption text-text-3">
                <tr>
                  <th scope="col" className={START}>
                    {t('statutory.perimeter.entity')}
                  </th>
                  <th scope="col" className={START}>
                    {t('statutory.perimeter.method')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('statutory.perimeter.interest')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('statutory.perimeter.control')}
                  </th>
                  <th scope="col" className={HEAD}>
                    {t('statutory.perimeter.factor')}
                  </th>
                  <th scope="col" className={START}>
                    {t('statutory.perimeter.holders')}
                  </th>
                  <th scope="col" className={START}>
                    {t('statutory.perimeter.note')}
                  </th>
                </tr>
              </thead>
              <tbody>
                {view.perimeter.map((r) => (
                  <tr
                    key={r.entity}
                    className="border-t border-border"
                    data-testid={`sc-perimeter-${r.entity}`}
                  >
                    <th scope="row" className="px-3 py-2 text-start font-medium">
                      <span className="tabular">{r.entity}</span>
                      <span className="ms-2 font-normal text-text-2">{name(r.entity)}</span>
                    </th>
                    <td className="px-3 py-2">
                      <StatusChip tone={methodTone(r.method)}>
                        {tc(`statutory.methods.${r.method}`)}
                      </StatusChip>
                    </td>
                    <td className={CELL}>{formatBps(r.interestBps)}</td>
                    <td className={`${CELL} text-text-2`}>{formatBps(r.controlBps)}</td>
                    <td className={`${CELL} text-text-2`}>{formatBps(r.factorBps)}</td>
                    <td className="px-3 py-2 text-text-2">{r.holders.join(', ') || '—'}</td>
                    <td className="px-3 py-2 text-caption text-text-2">
                      {r.note ? tc(`statutory.notes.${r.note}`) : ''}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </CardBody>
      </Card>
      {view.shares.length > 0 ? (
        <Card>
          <CardHeader title={t('statutory.shares.title')} subtitle={t('statutory.shares.subtitle')} />
          <CardBody>
            <div
              tabIndex={0}
              className="scroll-region overflow-x-auto rounded-md border border-border bg-surface"
            >
              <table className="w-full min-w-[32rem] text-small" data-testid="sc-shares">
                <caption className="sr-only">{t('statutory.shares.caption')}</caption>
                <thead className="text-caption text-text-3">
                  <tr>
                    <th scope="col" className={START}>
                      {t('statutory.shares.holder')}
                    </th>
                    <th scope="col" className={HEAD}>
                      {t('statutory.shares.register')}
                    </th>
                    <th scope="col" className={HEAD}>
                      {t('statutory.shares.ledger')}
                    </th>
                    <th scope="col" className={HEAD}>
                      {t('statutory.shares.gap')}
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {view.shares.map((s) => (
                    <tr
                      key={s.holder}
                      className="border-t border-border"
                      data-testid={`sc-shares-${s.holder}`}
                    >
                      <th scope="row" className="px-3 py-2 text-start font-medium">
                        {s.holder} <span className="ms-1 font-normal text-text-2">{name(s.holder)}</span>
                      </th>
                      <td className={CELL}>{money(s.registerCents, unit)}</td>
                      <td className={CELL}>{money(s.ledgerCents, unit)}</td>
                      <td className="px-3 py-2 text-end">
                        {s.gapCents === 0 ? (
                          <StatusChip tone="positive">{t('statutory.shares.ok')}</StatusChip>
                        ) : (
                          <StatusChip tone="warning">{money(s.gapCents, unit)}</StatusChip>
                        )}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </CardBody>
        </Card>
      ) : null}
    </>
  );
}
