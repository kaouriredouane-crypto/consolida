import { useCallback } from 'react';
import { EChart, tooltipStyle } from './echart';
import type { ChartTheme } from './theme';

interface Props {
  categories: string[];
  series: { name: string; values: (number | null)[] }[];
  format: (value: number) => string;
  label: string;
  className?: string;
}

/** Several series over the same categories, in the categorical palette (view builder). */
export function MultiLineChart({ categories, series, format, label, className }: Props) {
  const option = useCallback(
    (theme: ChartTheme) => ({
      grid: { left: 8, right: 16, top: 36, bottom: 8, containLabel: true },
      legend: {
        type: 'scroll',
        top: 0,
        left: 0,
        icon: 'roundRect',
        itemWidth: 12,
        itemHeight: 4,
        textStyle: { color: theme.text2, fontSize: 11 },
      },
      tooltip: {
        ...tooltipStyle(theme),
        trigger: 'axis',
        valueFormatter: (v: number | null) => (v === null || v === undefined ? '—' : format(v)),
      },
      xAxis: {
        type: 'category',
        data: categories,
        boundaryGap: false,
        axisLine: { lineStyle: { color: theme.border } },
        axisTick: { show: false },
        axisLabel: { color: theme.text3, fontSize: 11, hideOverlap: true },
      },
      yAxis: {
        type: 'value',
        splitLine: { lineStyle: { color: theme.grid } },
        axisLabel: { color: theme.text3, fontSize: 11, formatter: format },
      },
      series: series.map((s, i) => {
        const color = theme.series[i % theme.series.length];
        return {
          type: 'line',
          name: s.name,
          data: s.values,
          symbol: 'circle',
          symbolSize: 5,
          showSymbol: false,
          lineStyle: { color, width: 2 },
          itemStyle: { color },
        };
      }),
    }),
    [categories, series, format],
  );
  return <EChart option={option} label={label} className={className} />;
}
