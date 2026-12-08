import { useCallback } from 'react';
import { EChart, tooltipStyle } from './echart';
import type { ChartTheme } from './theme';

export interface BarSeries {
  name: string;
  values: number[];
  /** Index in the categorical palette, or `muted` for a reference series. */
  color: number | 'muted';
  stack?: string;
}

interface BarChartProps {
  categories: string[];
  series: BarSeries[];
  format: (value: number) => string;
  label: string;
  horizontal?: boolean;
  className?: string;
  showLegend?: boolean;
  /** Space kept above the bars for the legend, in pixels (default 32). */
  legendSpace?: number;
}

/** Sorted bars, grouped or stacked, with end-of-bar labels (DESIGN §6.4). */
export function BarChart({
  categories,
  series,
  format,
  label,
  horizontal = false,
  className,
  showLegend,
  legendSpace = 32,
}: BarChartProps) {
  const option = useCallback(
    (theme: ChartTheme) => {
      const valueAxis = {
        type: 'value',
        splitLine: { show: !horizontal, lineStyle: { color: theme.grid } },
        axisLabel: { show: !horizontal, color: theme.text3, fontSize: 11, formatter: format },
      };
      const categoryAxis = {
        type: 'category',
        data: categories,
        inverse: horizontal,
        axisLine: { lineStyle: { color: theme.border } },
        axisTick: { show: false },
        axisLabel: { color: theme.text2, fontSize: 11, interval: 0 },
      };
      const legend = showLegend ?? series.length > 2;
      return {
        grid: {
          left: 8,
          right: horizontal ? 64 : 8,
          top: legend ? legendSpace : 16,
          bottom: 8,
          containLabel: true,
        },
        legend: legend
          ? {
              top: 0,
              left: 0,
              icon: 'roundRect',
              itemWidth: 10,
              itemHeight: 10,
              textStyle: { color: theme.text2, fontSize: 11 },
            }
          : undefined,
        tooltip: {
          ...tooltipStyle(theme),
          trigger: 'axis',
          axisPointer: { type: 'shadow' },
          valueFormatter: format,
        },
        xAxis: horizontal ? valueAxis : categoryAxis,
        yAxis: horizontal ? categoryAxis : valueAxis,
        series: series.map((s, i) => ({
          type: 'bar',
          name: s.name,
          data: s.values,
          stack: s.stack,
          barMaxWidth: 28,
          itemStyle: {
            color:
              s.color === 'muted'
                ? `color-mix(in oklab, ${theme.text3} 45%, ${theme.surface})`
                : theme.series[s.color],
            borderRadius: s.stack ? 0 : horizontal ? [0, 3, 3, 0] : [3, 3, 0, 0],
          },
          label: {
            show: !s.stack || i === series.length - 1,
            position: horizontal ? 'right' : 'top',
            color: theme.text,
            fontSize: 11,
            formatter: (p: { value: number; dataIndex: number }) =>
              format(s.stack ? series.reduce((sum, x) => sum + (x.values[p.dataIndex] ?? 0), 0) : p.value),
          },
        })),
      };
    },
    [categories, series, format, horizontal, showLegend, legendSpace],
  );
  return <EChart option={option} label={label} className={className} />;
}
