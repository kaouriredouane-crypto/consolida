import type { CgncFigure } from '@/backend/generated/CgncFigure';
import { BarChart, type BarSeries } from '@/components/charts/bar-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useIsMobile } from '@/lib/use-media';
import { useFilters } from '@/stores/filters';
import { FigureTable } from './figure-table';

/** Balance-sheet structure N: assets and liabilities by block, N-1. */
export function StructureCard(props: {
  assets: CgncFigure[];
  liabilities: CgncFigure[];
  period: string;
  currency: string;
}) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const compact = useIsMobile();
  const blocks = (rows: CgncFigure[]) => rows.filter((r) => r.level === 'LINE');
  const categories = [t('cgncDashboard.structureCard.assets'), t('cgncDashboard.structureCard.liabilities')];
  // One stacked series per block: an asset block on the first bar only.
  const series: BarSeries[] = [
    ...blocks(props.assets).map((r, i) => ({
      name: tc(`cgncDashboard.structure.${r.key}`),
      values: [r.value, 0],
      color: i,
      stack: 'sheet',
    })),
    ...blocks(props.liabilities).map((r, i) => ({
      name: tc(`cgncDashboard.structure.${r.key}`),
      values: [0, r.value],
      color: 3 + i,
      stack: 'sheet',
    })),
  ];
  return (
    <ChartFrame
      title={t('cgncDashboard.structureCard.title')}
      subtitle={t('cgncDashboard.structureCard.subtitle', { period: props.period, currency: props.currency })}
      source={t('cgncDashboard.source')}
      figure={t('cgncDashboard.figure', { n: 2 })}
      titleId="cd-structure-title"
    >
      <div className="flex flex-col gap-4" data-testid="cd-structure">
        <BarChart
          categories={categories}
          series={series}
          format={(v) => formatAmount(v, unit)}
          label={t('cgncDashboard.structureCard.title')}
          horizontal
          showLegend
          legendSpace={compact ? 112 : 48}
          className={compact ? 'h-80' : 'h-60'}
        />
        <div className="grid grid-cols-1 gap-4 2xl:grid-cols-2">
          <FigureTable
            rows={props.assets}
            prefix="cgncDashboard.structure"
            caption={categories[0] ?? ''}
            testId="cd-assets"
          />
          <FigureTable
            rows={props.liabilities}
            prefix="cgncDashboard.structure"
            caption={categories[1] ?? ''}
            testId="cd-liabilities"
          />
        </div>
      </div>
    </ChartFrame>
  );
}
