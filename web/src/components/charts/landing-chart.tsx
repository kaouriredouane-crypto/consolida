import { useCallback } from 'react';
import { formatAmount, formatCompact, formatPeriod, type Unit } from '@/lib/format';
import { EChart, tooltipStyle } from './echart';
import type { ChartTheme } from './theme';

export interface LandingPoint {
  period: string;
  reference: number;
  compare: number | null;
  prior: number | null;
  projection: number | null;
  low: number | null;
  high: number | null;
}

interface Props {
  points: LandingPoint[];
  names: { reference: string; compare: string; prior: string | null; projection: string; band: string };
  unit: Unit;
  locale: string;
  label: string;
  className?: string;
  compact?: boolean;
  onSelect?: ((index: number) => void) | undefined;
}

/**
 * Trend with landing (D05, DESIGN §6.5): actual in accent, reference in
 * grey dashed, N-1 in light grey, projection in accent dashed over a band
 * between the lowest and the highest method.
 */
export function LandingChart({ points, names, unit, locale, label, className, compact, onSelect }: Props) {
  const option = useCallback(
    (theme: ChartTheme) => {
      // Join the projection to the last actual point so the line is continuous.
      const lastActual = points.reduce((acc, p, i) => (p.compare !== null ? i : acc), -1);
      const projection = points.map((p, i) =>
        i === lastActual && points[i + 1]?.projection != null ? p.compare : p.projection,
      );
      const bandBase = points.map((p) => p.low);
      // Thickness of the band, drawn stacked on its lower edge (geometry only).
      const bandSize = points.map((p) => (p.low !== null && p.high !== null ? p.high - p.low : null));
      const line = (name: string, data: (number | null)[], color: string, extra: object = {}) => ({
        type: 'line',
        name,
        data,
        symbol: 'circle',
        symbolSize: 5,
        showSymbol: false,
        connectNulls: false,
        lineStyle: { color, width: 2 },
        itemStyle: { color },
        ...extra,
      });
      return {
        grid: { left: 8, right: 16, top: 36, bottom: 8, containLabel: true },
        legend: {
          top: 0,
          left: 0,
          icon: 'roundRect',
          itemWidth: 12,
          itemHeight: 4,
          textStyle: { color: theme.text2, fontSize: 11 },
          data: [
            names.compare,
            names.reference,
            ...(names.prior ? [names.prior] : []),
            names.projection,
            names.band,
          ],
        },
        tooltip: {
          ...tooltipStyle(theme),
          trigger: 'axis',
          valueFormatter: (v: number | null) => (v === null || v === undefined ? '—' : formatCompact(v)),
        },
        xAxis: {
          type: 'category',
          data: points.map((p) => formatPeriod(p.period, locale, 'short')),
          boundaryGap: false,
          axisLine: { lineStyle: { color: theme.border } },
          axisTick: { show: false },
          axisLabel: { color: theme.text3, fontSize: compact ? 10 : 11, hideOverlap: true },
        },
        yAxis: {
          type: 'value',
          scale: true,
          splitLine: { lineStyle: { color: theme.grid } },
          axisLabel: { color: theme.text3, fontSize: 11, formatter: (v: number) => formatAmount(v, unit) },
        },
        series: [
          {
            type: 'line',
            name: names.band,
            data: bandBase,
            stack: 'band',
            // The band can sit below zero: stack its thickness on any sign.
            stackStrategy: 'all',
            symbol: 'none',
            lineStyle: { opacity: 0 },
            itemStyle: { color: theme.accent },
            tooltip: { show: false },
            silent: true,
          },
          {
            type: 'line',
            name: names.band,
            data: bandSize,
            stack: 'band',
            // The band can sit below zero: stack its thickness on any sign.
            stackStrategy: 'all',
            symbol: 'none',
            lineStyle: { opacity: 0 },
            itemStyle: { color: theme.accent },
            areaStyle: { color: theme.accent, opacity: 0.14 },
            tooltip: { show: false },
            silent: true,
          },
          line(
            names.reference,
            points.map((p) => p.reference),
            theme.text3,
            {
              lineStyle: { color: theme.text3, width: 1.5, type: 'dashed' },
            },
          ),
          ...(names.prior
            ? [
                line(
                  names.prior,
                  points.map((p) => p.prior),
                  theme.text3,
                  {
                    lineStyle: { color: theme.text3, width: 1.5, opacity: 0.5 },
                  },
                ),
              ]
            : []),
          line(names.projection, projection, theme.accent, {
            lineStyle: { color: theme.accent, width: 2, type: 'dashed' },
          }),
          line(
            names.compare,
            points.map((p) => p.compare),
            theme.accent,
            {
              lineStyle: { color: theme.accent, width: 2.5 },
              showSymbol: true,
            },
          ),
        ],
      };
    },
    [points, names, unit, locale, compact],
  );
  return (
    <EChart
      option={option}
      label={label}
      className={className}
      onClick={onSelect ? (p) => onSelect(p.dataIndex) : undefined}
    />
  );
}
