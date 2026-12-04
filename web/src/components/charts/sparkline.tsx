import { useCallback } from 'react';
import { EChart } from './echart';
import type { ChartTheme } from './theme';

interface SparklineProps {
  /** `null` where there is no value yet (months after the last actual). */
  actual: (number | null)[];
  budget: (number | null)[];
  label: string;
}

/** 12-month mini curve of a KPI card: budget grey dashed, actual in accent. */
export function Sparkline({ actual, budget, label }: SparklineProps) {
  const option = useCallback(
    (theme: ChartTheme) => ({
      grid: { left: 2, right: 2, top: 4, bottom: 4 },
      xAxis: { type: 'category', show: false, boundaryGap: false, data: actual.map((_, i) => i) },
      yAxis: { type: 'value', show: false, scale: true },
      series: [
        {
          type: 'line',
          data: budget,
          symbol: 'none',
          silent: true,
          lineStyle: { color: theme.text3, width: 1, type: 'dashed' },
        },
        {
          type: 'line',
          data: actual,
          symbol: 'none',
          silent: true,
          lineStyle: { color: theme.accent, width: 1.75 },
          areaStyle: { color: `color-mix(in oklab, ${theme.accent} 10%, transparent)` },
        },
      ],
    }),
    [actual, budget],
  );
  return <EChart option={option} label={label} className="h-10" />;
}
