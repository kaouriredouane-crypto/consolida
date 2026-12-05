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

/**
 * Budget → actual bridge (DESIGN §6.6): start and end bars in graphite,
 * increases in positive, decreases in negative (effect on result), thin
 * connectors and a value label on every bar.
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
        return [
          { coord: [i, level], symbol: 'none' },
          { coord: [i + 1, level], symbol: 'none' },
        ];
      });
      const mmad = (v: number) => formatAmount(v, 'MMAD');
      const range = cascadeRange(steps, geometry, truncate);
      return {
        grid: { left: 8, right: 8, top: 28, bottom: compact ? 8 : 40, containLabel: true },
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
        xAxis: {
          type: 'category',
          data: steps.map((s) => labelOf(s.code)),
          axisLine: { lineStyle: { color: theme.border } },
          axisTick: { show: false },
          // Many bars: slanted labels instead of overlapping ones.
          axisLabel:
            compact || steps.length > 8
              ? {
                  color: theme.text2,
                  fontSize: compact ? 10 : 11,
                  interval: 0,
                  rotate: compact ? 45 : 30,
                  width: compact ? 96 : 120,
                  overflow: 'truncate',
                }
              : { color: theme.text2, fontSize: 11, interval: 0, width: 84, overflow: 'break' },
        },
        yAxis: { type: 'value', show: false, min: range.min, max: range.max },
        series: [
          { type: 'bar', stack: 'w', silent: true, itemStyle: { color: 'transparent' }, data: base },
          {
            type: 'bar',
            stack: 'w',
            barMaxWidth: compact ? 22 : 36,
            data: bars.map((b) => ({ value: b.value, itemStyle: { ...b.itemStyle, borderRadius: 2 } })),
            label: {
              show: true,
              position: 'top',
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
    [steps, labelOf, compact, truncate],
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
