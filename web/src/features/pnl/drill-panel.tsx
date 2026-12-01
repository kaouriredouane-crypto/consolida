import { FileSpreadsheet } from 'lucide-react';
import { useCallback } from 'react';
import type { DemoSnapshot } from '@/backend';
import type { PnlRow } from '@/backend/generated/PnlRow';
import { BarChart } from '@/components/charts/bar-chart';
import type { Column } from '@/components/financial-table/financial-table';
import { Button } from '@/components/ui/button';
import { EmptyState } from '@/components/ui/empty-state';
import { SidePanel } from '@/components/ui/side-panel';
import { VarianceChip } from '@/components/ui/variance';
import type { Lookup } from '@/demo/use-demo';
import { formatAmount, formatBps, formatCompact, formatPeriod, formatSignedCompact } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

interface DrillPanelProps {
  data: DemoSnapshot;
  lookup: Lookup;
  row: PnlRow | null;
  column: Column;
  path: string[];
  consolidated: boolean;
  onClose: () => void;
}

/** EX-D10: from any figure down to the imported lines, in a side panel. */
export function DrillPanel({ data, lookup, row, column, path, consolidated, onClose }: DrillPanelProps) {
  const { t, tc, locale } = useCodeT();
  const accountCode = row?.id.match(/^A:(\d+)/)?.[1];
  const entityCode = row?.id.match(/:E:([A-Z]+)/)?.[1];
  const buCode = row?.id.match(/:B:([A-Z]+)/)?.[1];
  const drill = accountCode ? data.pnl.drills.find((d) => d.accountCode === accountCode) : undefined;
  const keep = (e: string, b: string) => (!entityCode || e === entityCode) && (!buCode || b === buCode);
  const byBu = drill?.byBu.filter((x) => keep(x.entityCode, x.buCode)) ?? [];
  const sources = drill?.sources.filter((x) => keep(x.entityCode, x.buCode)) ?? [];
  const fmtM = useCallback((v: number) => formatAmount(v, 'MMAD'), []);

  const value = row ? (column === 'variancePct' ? row.figures.variance : row.figures[column]) : 0;
  return (
    <SidePanel
      open={row !== null}
      onOpenChange={(open) => !open && onClose()}
      title={t('drill.title')}
      description={path.join(' › ')}
    >
      {row ? (
        <div className="flex flex-col gap-6" data-testid="drill-panel">
          <section>
            <p className="caption-label text-text-3">
              {tc(`common.${column === 'variancePct' ? 'variance' : column}`)}
            </p>
            <p className="mt-1 text-display font-semibold tracking-tight tabular">{formatCompact(value)}</p>
            <div className="mt-2 flex flex-wrap items-center gap-2 text-small text-text-2">
              <VarianceChip favorable={row.figures.favorable} up={row.figures.variance >= 0}>
                {formatSignedCompact(row.figures.variance)} ·{' '}
                {formatBps(row.figures.varianceBps, { signed: true })}
              </VarianceChip>
              <span className="tabular">
                {t('common.budget')} {formatCompact(row.figures.budget)}
              </span>
            </div>
            {consolidated && drill && drill.eliminated !== 0 ? (
              <p className="mt-3 rounded-sm bg-warning/10 px-3 py-2 text-small text-warning-text">
                {t('drill.eliminated', { value: formatCompact(drill.eliminated) })}
              </p>
            ) : null}
          </section>

          {byBu.length > 0 ? (
            <section aria-labelledby="drill-bu">
              <h3 id="drill-bu" className="text-h3 font-semibold">
                {t('drill.byBu')}
              </h3>
              <table className="mt-2 w-full text-small">
                <thead>
                  <tr className="border-b border-border text-text-3">
                    <th scope="col" className="caption-label py-2 text-start">
                      {t('common.bu')}
                    </th>
                    <th scope="col" className="caption-label py-2 text-end">
                      {t('common.budget')}
                    </th>
                    <th scope="col" className="caption-label py-2 text-end">
                      {t('common.actual')}
                    </th>
                    <th scope="col" className="caption-label py-2 text-end">
                      {t('common.variance')}
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {byBu.map((x) => (
                    <tr key={x.buCode} className="border-b border-border last:border-0">
                      <th scope="row" className="py-2 text-start font-normal">
                        {lookup.buName(x.buCode)}
                        <span className="block text-caption text-text-3">
                          {lookup.entityShort(x.entityCode)}
                        </span>
                      </th>
                      <td className="py-2 text-end text-text-2 tabular">{formatAmount(x.budget, 'kMAD')}</td>
                      <td className="py-2 text-end tabular">{formatAmount(x.actual, 'kMAD')}</td>
                      <td
                        className={`py-2 text-end tabular ${x.variance >= 0 ? 'text-positive-text' : 'text-negative'}`}
                      >
                        {x.variance > 0 ? '+' : ''}
                        {formatAmount(x.variance, 'kMAD')}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
              <p className="mt-1 text-caption text-text-3">{t('units.kMAD')}</p>
            </section>
          ) : null}

          {drill ? (
            <section aria-labelledby="drill-monthly">
              <h3 id="drill-monthly" className="text-h3 font-semibold">
                {t('drill.monthly')}
              </h3>
              <BarChart
                className="h-48"
                label={t('drill.monthly')}
                categories={drill.monthly.map((m) => formatPeriod(m.period, locale, 'short'))}
                format={fmtM}
                showLegend
                series={[
                  {
                    name: t('common.budget'),
                    values: drill.monthly.map((m) => Math.abs(m.budget)),
                    color: 'muted',
                  },
                  {
                    name: t('common.actual'),
                    values: drill.monthly.map((m) => Math.abs(m.actual)),
                    color: 0,
                  },
                ]}
              />
            </section>
          ) : null}

          {sources.length > 0 ? (
            <section aria-labelledby="drill-sources">
              <h3 id="drill-sources" className="text-h3 font-semibold">
                {t('drill.sources')}
              </h3>
              <ul className="mt-2 flex flex-col gap-2" data-testid="drill-sources">
                {sources.map((s) => (
                  <li
                    key={`${s.batchId}-${s.buCode}`}
                    className="flex gap-3 rounded-sm border border-border p-3"
                  >
                    <FileSpreadsheet className="mt-0.5 size-4 shrink-0 text-positive" aria-hidden="true" />
                    <div className="min-w-0 flex-1">
                      <p className="truncate text-small font-medium">
                        {t('drill.sourceLine', {
                          batch: String(s.batchId),
                          file: s.fileName,
                          sheet: s.sheet,
                          row: String(s.row),
                        })}
                      </p>
                      <p className="text-caption text-text-3">
                        {lookup.buName(s.buCode)} ·{' '}
                        {t('drill.importedBy', {
                          user: s.user,
                          date: formatPeriod(s.importedAt.slice(0, 7), locale),
                        })}
                      </p>
                    </div>
                    <span className="text-small font-medium tabular">{formatAmount(s.amount, 'kMAD')}</span>
                  </li>
                ))}
              </ul>
            </section>
          ) : null}

          <section aria-labelledby="drill-comments" className="rounded-md border border-dashed border-border">
            <h3 id="drill-comments" className="sr-only">
              {t('drill.comments')}
            </h3>
            <EmptyState
              title={t('states.emptyTitle')}
              body={t('drill.noComment')}
              action={
                <Button variant="secondary" size="sm">
                  {t('drill.addComment')}
                </Button>
              }
            />
          </section>
        </div>
      ) : null}
    </SidePanel>
  );
}
