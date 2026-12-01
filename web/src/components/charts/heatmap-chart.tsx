import { useCallback } from 'react';
import { formatBps } from '@/lib/format';
import { EChart, tooltipStyle } from './echart';
import type { ChartTheme } from './theme';

export interface HeatPoint {
  row: string;
  column: string;
  /** Variance in basis points, signed by effect on result. */
  bps: number | null;
}

interface HeatmapChartProps {
  rows: string[];
  columns: string[];
  points: HeatPoint[];
  rowLabel: (code: string) => string;
  columnLabel: (code: string) => string;
  label: string;
  className?: string;
}

/**
 * Entities × accounts matrix (D04): diverging palette centred on 0, steps
 * aligned on significance thresholds (±2 %, ±5 %).
 */
export function HeatmapChart({
  rows,
  columns,
  points,
  rowLabel,
  columnLabel,
  label,
  className,
}: HeatmapChartProps) {
  const option = useCallback(
    (theme: ChartTheme) => {
      const mix = (color: string, pct: number) => `color-mix(in oklab, ${color} ${pct}%, ${theme.surface})`;
      return {
        grid: { left: 8, right: 8, top: 8, bottom: 8, containLabel: true },
        tooltip: {
          ...tooltipStyle(theme),
          formatter: (p: { data: [number, number, number | null] }) =>
            `<b>${rowLabel(rows[p.data[1]] ?? '')}</b> · ${columnLabel(columns[p.data[0]] ?? '')}<br/>${formatBps(p.data[2], { signed: true })}`,
        },
        xAxis: {
          type: 'category',
          data: columns.map(columnLabel),
          position: 'top',
          axisLine: { show: false },
          axisTick: { show: false },
          axisLabel: { color: theme.text2, fontSize: 11, interval: 0, width: 80, overflow: 'break' },
        },
        yAxis: {
          type: 'category',
          data: rows.map(rowLabel),
          inverse: true,
          axisLine: { show: false },
          axisTick: { show: false },
          axisLabel: { color: theme.text, fontSize: 12 },
        },
        visualMap: {
          show: false,
          type: 'piecewise',
          dimension: 2,
          pieces: [
            { lt: -500, color: mix(theme.negative, 70) },
            { gte: -500, lt: -200, color: mix(theme.negative, 35) },
            { gte: -200, lte: 200, color: mix(theme.text3, 12) },
            { gt: 200, lte: 500, color: mix(theme.positive, 35) },
            { gt: 500, color: mix(theme.positive, 70) },
          ],
        },
        series: [
          {
            type: 'heatmap',
            data: points.map((p) => [columns.indexOf(p.column), rows.indexOf(p.row), p.bps]),
            itemStyle: { borderColor: theme.surface, borderWidth: 3, borderRadius: 6 },
            label: {
              show: true,
              color: theme.text,
              fontSize: 11,
              fontWeight: 500,
              formatter: (p: { data: [number, number, number | null] }) =>
                formatBps(p.data[2], { signed: true }),
            },
          },
        ],
      };
    },
    [rows, columns, points, rowLabel, columnLabel],
  );
  return <EChart option={option} label={label} className={className} />;
}
