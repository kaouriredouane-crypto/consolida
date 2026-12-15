import type PptxGenJS from 'pptxgenjs';
import type { Unit } from '@/lib/format';
import { cascadeGeometry, cascadeRange } from '@/components/charts/waterfall-geometry';
import type { XChart } from '../document';
import { BORDER, DOWN, FONT, GRAPHITE, INK, SERIES, TEXT_2, UP } from './palette';
import { labelFormat, plotted, unitFor } from './units';

export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** Names of the hidden parts of a cascade (they appear in the chart data). */
export interface CascadeNames {
  base: string;
  total: string;
  up: string;
  down: string;
}

/** Amounts drawn by a chart, to choose its unit. */
export function chartAmounts(chart: XChart): number[] {
  return chart.kind === 'cascade'
    ? chart.steps.map((s) => s.amount)
    : chart.series.flatMap((s) => s.values.filter((v): v is number => v !== null));
}

/**
 * Whether a chart has something to draw: PowerPoint asks to repair a
 * chart without categories, so an empty view falls back to its table.
 */
export function drawable(chart: XChart | undefined): chart is XChart {
  if (!chart) return false;
  return chart.kind === 'cascade'
    ? chart.steps.length > 0
    : chart.categories.length > 0 && chart.series.some((s) => s.values.length > 0);
}

/**
 * Value axis bounds of a cascade, in the slide unit, or none. PowerPoint
 * refuses a maximum that is not above the minimum (empty, all-zero or
 * nearly flat cascades, once rounded) and any value that is not finite.
 */
export function cascadeBounds(
  range: { min: number | undefined; max: number },
  unit: Unit,
): { valAxisMinVal?: number; valAxisMaxVal?: number } {
  const max = plotted(range.max, unit);
  const min = range.min === undefined ? 0 : plotted(range.min, unit);
  if (max === null || min === null || !Number.isFinite(max) || !Number.isFinite(min) || max <= min) return {};
  return range.min === undefined ? { valAxisMaxVal: max } : { valAxisMinVal: min, valAxisMaxVal: max };
}

/** Axes and labels shared by every chart (DESIGN §6.4 and §6.5). */
function common(box: Box, unit: Unit) {
  return {
    ...box,
    fontFace: FONT,
    catAxisLabelFontFace: FONT,
    valAxisLabelFontFace: FONT,
    catAxisLabelColor: TEXT_2,
    valAxisLabelColor: TEXT_2,
    catAxisLabelFontSize: 10,
    valAxisLabelFontSize: 9,
    catAxisLineShow: true,
    catAxisLineColor: BORDER,
    valAxisLineShow: false,
    catGridLine: { style: 'none' as const },
    valGridLine: { color: BORDER, size: 0.5 },
    valAxisLabelFormatCode: labelFormat(unit).replace(/;;$/, ';0'),
    dataLabelFormatCode: labelFormat(unit),
    dataLabelFontFace: FONT,
    dataLabelFontSize: 9,
    dataLabelColor: INK,
    legendFontFace: FONT,
    legendFontSize: 10,
    legendColor: TEXT_2,
    displayBlanksAs: 'gap',
  };
}

/**
 * Adds a native, editable chart (EX-E02) and returns its unit. A cascade
 * is drawn as stacked bars: an invisible base, then the total, increase
 * and decrease parts (DESIGN §6.6).
 */
export function addChart(
  pptx: PptxGenJS,
  slide: PptxGenJS.Slide,
  chart: XChart,
  box: Box,
  accent: string,
  names: CascadeNames,
): Unit {
  if (chart.kind === 'cascade') {
    // Unit from the largest level, so that a small holding keeps its bars.
    const bars = cascadeGeometry(chart.steps);
    const range = cascadeRange(chart.steps, bars, true);
    const unit = unitFor([range.high, range.low].filter(Number.isFinite));
    const part = (tone: 'total' | 'up' | 'down') =>
      bars.map((b) => (b.tone === tone ? plotted(b.value, unit) : 0) ?? 0);
    const data = [
      { name: names.base, labels: chart.labels, values: bars.map((b) => plotted(b.base, unit) ?? 0) },
      { name: names.total, labels: chart.labels, values: part('total') },
      { name: names.up, labels: chart.labels, values: part('up') },
      { name: names.down, labels: chart.labels, values: part('down') },
    ];
    slide.addChart(pptx.ChartType.bar, data, {
      ...common(box, unit),
      barDir: 'col',
      barGrouping: 'stacked',
      barGapWidthPct: 60,
      chartColors: ['transparent', GRAPHITE, UP, DOWN],
      // Axis hidden and truncated as on the screen; every bar carries its value.
      valAxisHidden: true,
      valGridLine: { style: 'none' },
      ...cascadeBounds(range, unit),
      showValue: true,
      dataLabelPosition: 'inEnd',
      dataLabelColor: 'FFFFFF',
      dataLabelFontBold: true,
      catAxisLabelRotate: chart.steps.length > 8 ? -30 : 0,
      showLegend: false,
    });
    return unit;
  }
  const unit = unitFor(chartAmounts(chart));
  const data = chart.series.map((s) => ({
    name: s.name,
    labels: chart.categories,
    values: s.values.map((v) => plotted(v, unit)),
  }));
  const colors = [accent, ...SERIES];
  if (chart.kind === 'line') {
    slide.addChart(pptx.ChartType.line, data as PptxGenJS.OptsChartData[], {
      ...common(box, unit),
      chartColors: colors,
      lineSize: 2,
      lineDataSymbol: 'circle',
      lineDataSymbolSize: 5,
      showLegend: chart.series.length > 1,
      legendPos: 'b',
    });
  } else {
    slide.addChart(pptx.ChartType.bar, data as PptxGenJS.OptsChartData[], {
      ...common(box, unit),
      barDir: chart.categories.length > 6 ? 'bar' : 'col',
      barGapWidthPct: 50,
      chartColors: colors,
      showValue: chart.categories.length <= 12,
      dataLabelPosition: 'outEnd',
      showLegend: chart.series.length > 1,
      legendPos: 'b',
    });
  }
  return unit;
}
