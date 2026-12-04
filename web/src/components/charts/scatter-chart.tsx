import { useCallback } from 'react';
import { formatAmount, formatBps, type Unit } from '@/lib/format';
import { EChart, tooltipStyle } from './echart';
import type { ChartTheme } from './theme';

export interface ScatterPoint {
  label: string;
  /** Size (revenue, cents). */
  x: number;
  /** Margin, basis points. */
  y: number;
  /** Coverage is partial: the point is drawn hollow. */
  partial: boolean;
}

interface Props {
  points: ScatterPoint[];
  xName: string;
  yName: string;
  unit: Unit;
  label: string;
  className?: string;
}

/** Margin × size of the values of an axis (D06), labelled directly. */
export function ScatterChart({ points, xName, yName, unit, label, className }: Props) {
  const option = useCallback(
    (theme: ChartTheme) => ({
      grid: { left: 8, right: 24, top: 24, bottom: 28, containLabel: true },
      tooltip: {
        ...tooltipStyle(theme),
        trigger: 'item',
        formatter: (p: { dataIndex: number }) => {
          const d = points[p.dataIndex];
          if (!d) return '';
          return `<b>${d.label}</b><br/>${xName} : ${formatAmount(d.x, unit)}<br/>${yName} : ${formatBps(d.y)}`;
        },
      },
      xAxis: {
        type: 'value',
        name: xName,
        nameLocation: 'middle',
        nameGap: 24,
        nameTextStyle: { color: theme.text3, fontSize: 11 },
        splitNumber: 4,
        splitLine: { lineStyle: { color: theme.grid } },
        axisLabel: {
          color: theme.text3,
          fontSize: 11,
          hideOverlap: true,
          formatter: (v: number) => formatAmount(v, unit),
        },
      },
      yAxis: {
        type: 'value',
        name: yName,
        nameTextStyle: { color: theme.text3, fontSize: 11, align: 'left' },
        splitLine: { lineStyle: { color: theme.grid } },
        axisLabel: { color: theme.text3, fontSize: 11, formatter: (v: number) => formatBps(v) },
      },
      series: [
        {
          type: 'scatter',
          symbolSize: 14,
          data: points.map((p) => ({
            value: [p.x, p.y],
            // Points on the right half are labelled on their left, inside the plot.
            label: { position: p.x > Math.max(0, ...points.map((q) => q.x)) / 2 ? 'left' : 'right' },
            itemStyle: p.partial
              ? { color: theme.surface, borderColor: theme.accent, borderWidth: 2 }
              : { color: theme.accent },
          })),
          label: {
            show: true,
            position: 'right',
            color: theme.text2,
            fontSize: 11,
            formatter: (p: { dataIndex: number }) => points[p.dataIndex]?.label ?? '',
          },
          markLine: {
            silent: true,
            symbol: 'none',
            label: { show: false },
            lineStyle: { color: theme.border, type: 'solid' },
            data: [{ yAxis: 0 }],
          },
        },
      ],
    }),
    [points, xName, yName, unit],
  );
  return <EChart option={option} label={label} className={className} />;
}
