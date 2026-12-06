import { useCallback } from 'react';
import { formatAmount, formatSignedCompact } from '@/lib/format';
import { EChart, tooltipStyle } from './echart';
import type { ChartTheme } from './theme';
import { cascadeGeometry, cascadeRange } from './waterfall-geometry';

interface WaterfallChartProps {
  steps: { code: string; kind: 'START' | 'DELTA' | 'END'; amount: number }[];
  labelOf: (code: string) => string;
  label: string;
  className?: string;
  compact?: boolean;
  /** Starts the vertical axis near the effects instead of 0. */
  truncate?: boolean;
  /** Click on a bar (index in `steps`). */
  onSelect?: (index: number) => void;
}

/** Above this many bars, labels no longer fit under vertical bars. */
const VERTICAL_MAX_STEPS = 8;
/** Height of one bar row in the horizontal layout, in pixels. */
const ROW_HEIGHT = 30;

/**
 * Budget → actual bridge (DESIGN §6.6): start and end bars in graphite,
 * increases in positive, decreases in negative (effect on result), thin
 * connectors and a value label on every bar.
 *
 * With many bars (or on mobile) the bridge is drawn horizontally, one row
 * per step read from top to bottom, so that every label stays whole and
 * horizontal instead of being slanted or truncated.
 */
export function WaterfallChart({
  steps,
  labelOf,
  label,
  className,
  compact = false,
  truncate = true,
  onSelect,
}: WaterfallChartProps) {
  const horizontal = compact || steps.length > VERTICAL_MAX_STEPS;
  const option = useCallback(
    (theme: ChartTheme) => {
      const geometry = cascadeGeometry(steps);
      const base = geometry.map((g) => g.base);
      const color = { total: theme.graphite, up: theme.positive, down: theme.negative };
      const bars = geometry.map((g) => ({
        value: g.value,
        itemStyle: { color: color[g.tone] },
        signed: g.signed,
      }));
      const tops = bars.map((b, i) => (base[i] ?? 0) + b.value);
      const connectors = steps.slice(0, -1).map((step, i) => {
        const level = step.kind === 'DELTA' ? ((bars[i]?.signed ?? 0) >= 0 ? tops[i] : base[i]) : tops[i];
        const at = (row: number) => (horizontal ? [level, row] : [row, level]);
        return [
          { coord: at(i), symbol: 'none' },
          { coord: at(i + 1), symbol: 'none' },
        ];
      });
      const mmad = (v: number) => formatAmount(v, 'MMAD');
      const range = cascadeRange(steps, geometry, truncate);
      const categories = steps.map((s) => labelOf(s.code));
      const valueAxis = { type: 'value', show: false, min: range.min, max: range.max };
      const categoryAxis = horizontal
        ? {
            type: 'category',
            data: categories,
            inverse: true,
            axisLine: { lineStyle: { color: theme.border } },
            axisTick: { show: false },
            axisLabel: {
              color: theme.text2,
              fontSize: compact ? 11 : 12,
              interval: 0,
              width: compact ? 128 : 216,
              // Phone: long names wrap on two lines within the 30 px row.
              overflow: compact ? 'break' : 'truncate',
              lineHeight: 13,
              margin: 12,
            },
          }
        : {
            type: 'category',
            data: categories,
            axisLine: { lineStyle: { color: theme.border } },
            axisTick: { show: false },
            axisLabel: { color: theme.text2, fontSize: 11, interval: 0, width: 84, overflow: 'break' },
          };
      return {
        grid: horizontal
          ? { left: 4, right: 56, top: 4, bottom: 4, containLabel: true }
          : { left: 8, right: 8, top: 28, bottom: 8, containLabel: true },
        tooltip: {
          ...tooltipStyle(theme),
          trigger: 'item',
          formatter: (p: { dataIndex: number }) => {
            const step = steps[p.dataIndex];
            if (!step) return '';
            const value =
              step.kind === 'DELTA' ? formatSignedCompact(step.amount) : `${mmad(step.amount)} M MAD`;
            return `<b>${labelOf(step.code)}</b><br/>${value}`;
          },
        },
        xAxis: horizontal ? valueAxis : categoryAxis,
        yAxis: horizontal ? categoryAxis : valueAxis,
        series: [
          { type: 'bar', stack: 'w', silent: true, itemStyle: { color: 'transparent' }, data: base },
          {
            type: 'bar',
            stack: 'w',
            barMaxWidth: horizontal ? 18 : 36,
            data: bars.map((b) => ({ value: b.value, itemStyle: { ...b.itemStyle, borderRadius: 2 } })),
            label: {
              show: true,
              position: horizontal ? 'right' : 'top',
              color: theme.text,
              fontSize: compact ? 10 : 11,
              fontWeight: 600,
              formatter: (p: { dataIndex: number }) => {
                const bar = bars[p.dataIndex];
                const step = steps[p.dataIndex];
                if (!bar || !step) return '';
                return step.kind === 'DELTA'
                  ? `${bar.signed >= 0 ? '+' : '−'}${mmad(Math.abs(bar.signed))}`
                  : mmad(bar.signed);
              },
            },
            markLine: {
              silent: true,
              symbol: 'none',
              lineStyle: { color: theme.text3, width: 1, type: 'solid' },
              label: { show: false },
              data: connectors,
            },
          },
        ],
      };
    },
    [steps, labelOf, compact, truncate, horizontal],
  );
  return (
    <EChart
      option={option}
      label={label}
      className={className}
      style={horizontal ? { height: steps.length * ROW_HEIGHT + 16 } : undefined}
      onClick={onSelect ? (p) => onSelect(p.dataIndex) : undefined}
    />
  );
}
