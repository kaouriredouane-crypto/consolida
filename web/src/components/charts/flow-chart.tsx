import { useCallback } from 'react';
import type { ResultFlows } from '@/backend/generated/ResultFlows';
import { formatCompact } from '@/lib/format';
import { EChart, tooltipStyle, type ChartClick, type EChartsOption } from './echart';
import type { ChartTheme } from './theme';

interface Props {
  flows: ResultFlows;
  /** Display label of a node (statement row id or `INCOME`). */
  labelOf: (id: string) => string;
  label: string;
  compact?: boolean;
  className?: string | undefined;
  /** A click on a statement line or a balance (not the income pool). */
  onSelect?: ((rowId: string) => void) | undefined;
}

const isBalance = (id: string) => id.startsWith('S:');

/**
 * « Le flux du résultat » (DESIGN §5, signature): a flow diagram from the
 * income to the net result. The flows come from consolida-core; this
 * component only draws them. Balances in accent, charges in light ink.
 */
export function FlowChart({ flows, labelOf, label, compact = false, className, onSelect }: Props) {
  const option = useCallback(
    (theme: ChartTheme): EChartsOption => {
      const ids = new Set<string>();
      flows.links.forEach((l) => {
        ids.add(l.source);
        ids.add(l.target);
      });
      const colorOf = (id: string) =>
        isBalance(id) ? theme.accent : id === 'INCOME' ? theme.graphite : theme.text3;
      return {
        // The flows unroll from left to right on first display (the signature).
        animationDuration: theme.reducedMotion ? 0 : 900,
        animationEasing: 'cubicOut',
        tooltip: {
          ...tooltipStyle(theme),
          trigger: 'item',
          formatter: (p: {
            dataType?: string;
            data: { source?: string; target?: string; value?: number; name?: string };
          }) =>
            p.dataType === 'edge'
              ? `${labelOf(p.data.source ?? '')} → ${labelOf(p.data.target ?? '')} : ${formatCompact(p.data.value ?? 0)}`
              : labelOf(p.data.name ?? ''),
        },
        series: [
          {
            type: 'sankey',
            left: 4,
            right: compact ? 96 : 170,
            top: 24,
            bottom: 28,
            nodeWidth: compact ? 6 : 8,
            nodeGap: compact ? 8 : 12,
            nodeAlign: 'left',
            layoutIterations: 0,
            draggable: false,
            emphasis: { focus: 'adjacency' },
            data: [...ids].map((id) => ({
              name: id,
              itemStyle: { color: colorOf(id), borderWidth: 0 },
            })),
            links: flows.links.map((l) => ({
              source: l.source,
              target: l.target,
              value: l.amount,
              lineStyle: {
                color: isBalance(l.target) ? theme.accent : theme.text3,
                opacity: isBalance(l.target) ? 0.32 : 0.18,
                curveness: 0.5,
              },
            })),
            label: {
              color: theme.text,
              fontSize: compact ? 10 : 11,
              lineHeight: 14,
              // Two short lines (name, then amount) keep the columns legible.
              formatter: (p: { name: string; value: number }) =>
                compact ? labelOf(p.name) : `${labelOf(p.name)}\n{v|${formatCompact(p.value)}}`,
              rich: { v: { color: theme.text2, fontSize: 11, fontWeight: 600 } },
              textBorderColor: theme.surface,
              textBorderWidth: 3,
            },
          },
        ],
      };
    },
    [flows, labelOf, compact],
  );
  const onClick = useCallback(
    (p: ChartClick) => {
      const id = p.dataType === 'node' ? p.name : undefined;
      if (id && id !== 'INCOME') onSelect?.(id);
    },
    [onSelect],
  );
  return (
    <EChart option={option} label={label} className={className} onClick={onSelect ? onClick : undefined} />
  );
}
