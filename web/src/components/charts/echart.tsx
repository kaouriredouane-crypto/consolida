import { BarChart, HeatmapChart, LineChart, SankeyChart, ScatterChart } from 'echarts/charts';
import {
  AriaComponent,
  GridComponent,
  LegendComponent,
  MarkLineComponent,
  TooltipComponent,
  VisualMapComponent,
} from 'echarts/components';
import * as echarts from 'echarts/core';
import { CanvasRenderer } from 'echarts/renderers';
import { useEffect, useRef, type CSSProperties } from 'react';
import { cn } from '@/lib/cn';
import { useChartTheme, type ChartTheme } from './theme';

echarts.use([
  BarChart,
  LineChart,
  HeatmapChart,
  ScatterChart,
  SankeyChart,
  GridComponent,
  LegendComponent,
  TooltipComponent,
  VisualMapComponent,
  MarkLineComponent,
  AriaComponent,
  CanvasRenderer,
]);

export type EChartsOption = echarts.EChartsCoreOption;

/** What a click on the chart hit: a data index, or a flow node or link by name. */
export interface ChartClick {
  dataIndex: number;
  dataType?: 'node' | 'edge' | undefined;
  name?: string | undefined;
}

interface EChartProps {
  /** Builds the option from the current theme colours. */
  option: (theme: ChartTheme) => EChartsOption;
  /** Accessible description of the chart (its message). */
  label: string;
  className?: string | undefined;
  /** Inline size, for a height derived from the data (e.g. one row per bar). */
  style?: CSSProperties | undefined;
  onClick?: ((params: ChartClick) => void) | undefined;
}

/** Thin wrapper over Apache ECharts (canvas), themed by the design tokens. */
export function EChart({ option, label, className, style, onClick }: EChartProps) {
  const ref = useRef<HTMLDivElement>(null);
  const chart = useRef<echarts.ECharts | null>(null);
  const theme = useChartTheme();

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const instance = echarts.init(el, undefined, { renderer: 'canvas' });
    chart.current = instance;
    const observer = new ResizeObserver(() => instance.resize());
    observer.observe(el);
    return () => {
      observer.disconnect();
      instance.dispose();
      chart.current = null;
    };
  }, []);

  useEffect(() => {
    const instance = chart.current;
    if (!instance) return;
    instance.setOption(
      {
        animation: !theme.reducedMotion,
        animationDuration: 200,
        textStyle: { fontFamily: theme.font, color: theme.text2 },
        aria: { enabled: true, label: { description: label } },
        ...option(theme),
      },
      { notMerge: true },
    );
  }, [option, theme, label]);

  useEffect(() => {
    const instance = chart.current;
    if (!instance || !onClick) return;
    const handler = (p: unknown) => onClick(p as ChartClick);
    instance.on('click', handler);
    return () => {
      instance.off('click', handler);
    };
  }, [onClick]);

  return (
    <div ref={ref} role="img" aria-label={label} className={cn('h-60 w-full', className)} style={style} />
  );
}

/** Common tooltip look. */
export function tooltipStyle(theme: ChartTheme) {
  return {
    backgroundColor: theme.surface,
    borderColor: theme.border,
    borderWidth: 1,
    padding: [8, 12],
    textStyle: { color: theme.text, fontFamily: theme.font, fontSize: 12 },
    extraCssText: 'box-shadow: var(--shadow-float); border-radius: 3px;',
  };
}
