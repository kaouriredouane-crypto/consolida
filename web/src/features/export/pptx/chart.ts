import type PptxGenJS from 'pptxgenjs';
import type { Unit } from '@/lib/format';
import { cascadeGeometry, cascadeRange } from '@/components/charts/waterfall-geometry';
import type { XChart } from '../document';
import { addFlow } from './flow';
import { BORDER, DOWN, FONT, GRAPHITE, INK, SERIES, TEXT_2, UP } from './palette';
import { labelFormat, plotted, scaled, unitFor } from './units';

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
  if (chart.kind === 'flow') return chart.links.map((l) => l.amount);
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
  if (chart.kind === 'flow') return chart.links.some((l) => l.amount > 0);
  return chart.kind === 'cascade'
    ? chart.steps.length > 0
    : chart.categories.length > 0 && chart.series.some((s) => s.values.length > 0);
}

/** Round step of an axis spanning `span` (1, 2 or 5 times a power of ten). */
function roundStep(span: number): number {
  const raw = span / 4;
  const power = 10 ** Math.floor(Math.log10(raw));
  const ratio = raw / power;
  return (ratio <= 1 ? 1 : ratio <= 2 ? 2 : ratio <= 5 ? 5 : 10) * power;
}

/**
 * Value axis bounds of a cascade, in the slide unit, or none. The bounds
 * are rounded outwards so that every bar stays inside the axis. PowerPoint
 * refuses a maximum that is not above the minimum and any value that is
 * not finite, so empty, all-zero or nearly flat cascades keep its default.
 */
export function cascadeBounds(
  range: { min: number | undefined; max: number },
  unit: Unit,
): { valAxisMinVal?: number; valAxisMaxVal?: number } {
  if (!Number.isFinite(range.max) || (range.min !== undefined && !Number.isFinite(range.min))) return {};
  const max = scaled(range.max, unit);
  const min = range.min === undefined ? 0 : scaled(range.min, unit);
  if (!(max - min >= 0.01)) return {};
  const step = roundStep(max - min);
  const top = Math.ceil(max / step) * step;
  const bottom = Math.max(0, Math.floor(min / step) * step);
  const tidy = (v: number) => Number(v.toPrecision(12));
  if (!(top > bottom)) return {};
  return range.min === undefined
    ? { valAxisMaxVal: tidy(top) }
    : { valAxisMinVal: tidy(bottom), valAxisMaxVal: tidy(top) };
}

/**
 * Unit of a cascade: from its largest level, so that a small holding keeps
 * its bars, but one step smaller when every effect is below one unit, so
 * that effects of a few hundred thousand dirhams on a result of several
 * hundred millions keep a readable label.
 */
export function cascadeUnit(levels: number[], effects: number[]): Unit {
  const unit = unitFor(levels);
  const largest = effects.reduce((m, v) => Math.max(m, Math.abs(v)), 0);
  if (unit === 'MMAD' && largest > 0 && largest < 100_000_000) return 'kMAD';
  if (unit === 'kMAD' && largest > 0 && largest < 100_000) return 'MAD';
  return unit;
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
  if (chart.kind === 'flow') return addFlow(pptx, slide, chart, box, accent);
  if (chart.kind === 'cascade') {
    // Unit from the largest level, so that a small holding keeps its bars.
    const bars = cascadeGeometry(chart.steps);
    const range = cascadeRange(chart.steps, bars, true);
    const unit = cascadeUnit(
      [range.high, range.low].filter(Number.isFinite),
      chart.steps.filter((s) => s.kind === 'DELTA').map((s) => s.amount),
    );
    const part = (tone: 'total' | 'up' | 'down') =>
      bars.map((b) => (b.tone === tone ? scaled(b.value, unit) : 0));
    const data = [
      { name: names.base, labels: chart.labels, values: bars.map((b) => scaled(b.base, unit)) },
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
