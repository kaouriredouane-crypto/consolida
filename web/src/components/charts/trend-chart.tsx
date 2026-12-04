import { useCallback } from 'react';
import { formatAmount, formatCompact } from '@/lib/format';
import { EChart, tooltipStyle } from './echart';
import type { ChartTheme } from './theme';

export interface TrendSeries {
  name: string;
  values: (number | null)[];
  role: 'actual' | 'budget' | 'prior';
}

interface TrendChartProps {
  periods: string[];
  series: TrendSeries[];
  label: string;
  className?: string;
  /** Formats axis and tooltip values (default: compact amounts). */
  format?: ((value: number) => string) | undefined;
}

/**
 * Monthly trend (D05): actual in accent, budget in grey dashed, prior year
 * in light grey; direct label on the last point instead of a legend.
 */
export function TrendChart({ periods, series, label, className, format }: TrendChartProps) {
  const option = useCallback(
    (theme: ChartTheme) => ({
      grid: { left: 8, right: 72, top: 16, bottom: 8, containLabel: true },
      tooltip: {
        ...tooltipStyle(theme),
        trigger: 'axis',
        valueFormatter: (v: number | null) =>
          v === null || v === undefined ? '—' : format ? format(v) : formatCompact(v),
      },
      xAxis: {
        type: 'category',
        data: periods,
        boundaryGap: false,
        axisLine: { lineStyle: { color: theme.border } },
        axisTick: { show: false },
        axisLabel: { color: theme.text3, fontSize: 11 },
      },
      yAxis: {
        type: 'value',
        splitLine: { lineStyle: { color: theme.grid } },
        axisLabel: {
          color: theme.text3,
          fontSize: 11,
          formatter: (v: number) => (format ? format(v) : formatAmount(v, 'MMAD')),
        },
      },
      series: series.map((s) => {
        const color = s.role === 'actual' ? theme.accent : theme.text3;
        return {
          type: 'line',
          name: s.name,
          data: s.values,
          symbol: s.role === 'actual' ? 'circle' : 'none',
          symbolSize: 5,
          showSymbol: false,
          lineStyle: {
            color,
            width: s.role === 'actual' ? 2.5 : 1.5,
            type: s.role === 'budget' ? 'dashed' : 'solid',
            opacity: s.role === 'prior' ? 0.55 : 1,
          },
          itemStyle: { color },
          endLabel: {
            show: true,
            color: s.role === 'actual' ? theme.accent : theme.text2,
            fontSize: 11,
            fontWeight: s.role === 'actual' ? 600 : 400,
            formatter: () => s.name,
            offset: s.role === 'budget' ? [0, 12] : s.role === 'actual' ? [0, -6] : [0, 0],
          },
        };
      }),
    }),
    [periods, series, format],
  );
  return <EChart option={option} label={label} className={className} />;
}
