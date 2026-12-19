import { cascadeGeometry, cascadeRange } from '@/components/charts/waterfall-geometry';
import { formatAmount, type Unit } from '@/lib/format';
import type { XChart } from '../document';
import { BORDER, DOWN, GRAPHITE, INK, SERIES, TEXT_2, TEXT_3, UP } from '../pptx/palette';
import { cascadeUnit, chartAmounts } from '../pptx/chart';
import { unitFor } from '../pptx/units';
import { drawFlow } from './flow';
import type { Painter } from './painter';

export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

const LABEL = { size: 7.5, color: TEXT_2 };
const VALUE = { size: 7.5, color: INK, bold: true };

/** Round steps for an axis: 1, 2 or 5 × 10ⁿ. */
export function niceStep(span: number, count = 4): number {
  if (span <= 0) return 1;
  const raw = span / count;
  const pow = 10 ** Math.floor(Math.log10(raw));
  const m = raw / pow;
  return (m <= 1 ? 1 : m <= 2 ? 2 : m <= 5 ? 5 : 10) * pow;
}

/** Category labels under the plot, on up to two lines. */
function categories(p: Painter, labels: string[], box: Box, slot: number) {
  labels.forEach((label, i) => {
    const lines = p.wrap(label, slot - 4, LABEL, 2);
    lines.forEach((l, j) =>
      p.text(l, box.x + i * slot + 2, box.y + box.h + 4 + j * 9, slot - 4, { ...LABEL, align: 'center' }),
    );
  });
}

function legend(p: Painter, names: string[], colors: string[], box: Box) {
  let x = box.x;
  const y = box.y + box.h + 26;
  names.forEach((name, i) => {
    p.rect(x, y + 1, 8, 6, colors[i % colors.length] ?? GRAPHITE);
    const w = p.width(name, LABEL);
    p.text(name, x + 11, y, w + 2, LABEL);
    x += w + 26;
  });
}

/**
 * Cascade (DESIGN §6.6): start and end in graphite, increases in positive,
 * decreases in negative, thin connectors, a value on every bar, axis
 * truncated as on the screen.
 */
function cascade(p: Painter, chart: Extract<XChart, { kind: 'cascade' }>, box: Box): Unit {
  const bars = cascadeGeometry(chart.steps);
  const range = cascadeRange(chart.steps, bars, true);
  const unit = cascadeUnit(
    [range.high, range.low].filter(Number.isFinite),
    chart.steps.filter((s) => s.kind === 'DELTA').map((s) => s.amount),
  );
  const lo = range.min ?? Math.min(0, range.low);
  const span = range.max - lo || 1;
  const y = (v: number) => box.y + box.h - ((Math.max(v, lo) - lo) / span) * box.h;
  const slot = box.w / Math.max(bars.length, 1);
  const barW = Math.min(slot * 0.6, 46);
  bars.forEach((b, i) => {
    const x = box.x + i * slot + (slot - barW) / 2;
    const top = y(b.base + b.value);
    const bottom = y(b.base);
    p.rect(
      x,
      top,
      barW,
      Math.max(bottom - top, 0.5),
      b.tone === 'total' ? GRAPHITE : b.tone === 'up' ? UP : DOWN,
    );
    const text =
      b.tone === 'total'
        ? formatAmount(b.signed, unit)
        : `${b.signed >= 0 ? '+' : ''}${formatAmount(b.signed, unit)}`;
    p.text(text, x - 10, top - 11, barW + 20, { ...VALUE, align: 'center' });
    const next = bars[i + 1];
    if (next) {
      const level = b.tone === 'down' ? bottom : top;
      p.line(x + barW, level, x + slot, level, TEXT_3, 0.4);
    }
  });
  p.line(box.x, box.y + box.h, box.x + box.w, box.y + box.h, BORDER, 0.75);
  categories(p, chart.labels, box, slot);
  return unit;
}

/** Value axis: light horizontal grid, labels on the left, zero line marked. */
function grid(p: Painter, box: Box, lo: number, hi: number, unit: Unit, y: (v: number) => number) {
  const step = niceStep(hi - lo);
  for (let v = Math.ceil(lo / step) * step; v <= hi + 1e-9; v += step) {
    const yy = y(v);
    p.line(box.x, yy, box.x + box.w, yy, v === 0 ? TEXT_3 : BORDER, v === 0 ? 0.75 : 0.4);
    p.text(formatAmount(Math.round(v), unit), box.x - 46, yy - 4, 42, { ...LABEL, size: 7, align: 'right' });
  }
}

function bounds(values: number[], withZero: boolean): [number, number] {
  let lo = Math.min(...values, withZero ? 0 : Infinity);
  let hi = Math.max(...values, withZero ? 0 : -Infinity);
  if (lo === hi) [lo, hi] = [lo - 1, hi + 1];
  const pad = (hi - lo) * 0.08;
  return [withZero && lo === 0 ? 0 : lo - pad, hi + pad];
}

function series(p: Painter, chart: Extract<XChart, { kind: 'bar' | 'line' }>, box: Box, accent: string) {
  const unit = unitFor(chartAmounts(chart));
  const colors = [accent, ...SERIES];
  const values = chart.series.flatMap((s) => s.values.filter((v): v is number => v !== null));
  if (values.length === 0) return;
  const [lo, hi] = bounds(values, chart.kind === 'bar');
  const plot = { ...box, x: box.x + 48, w: box.w - 48 };
  const y = (v: number) => plot.y + plot.h - ((v - lo) / (hi - lo)) * plot.h;
  grid(p, plot, lo, hi, unit, y);
  const slot = plot.w / Math.max(chart.categories.length, 1);
  if (chart.kind === 'bar') {
    const n = chart.series.length;
    const barW = Math.min((slot * 0.7) / n, 30);
    chart.series.forEach((s, k) =>
      s.values.forEach((v, i) => {
        if (v === null) return;
        const x = plot.x + i * slot + (slot - barW * n) / 2 + k * barW;
        const top = y(Math.max(v, 0));
        const bottom = y(Math.min(v, 0));
        p.rect(x, top, barW - 1, Math.max(bottom - top, 0.5), colors[k % colors.length] ?? accent);
        if (chart.categories.length <= 12)
          p.text(formatAmount(v, unit), x - 12, v >= 0 ? top - 10 : bottom + 2, barW + 24, {
            ...VALUE,
            size: 7,
            align: 'center',
          });
      }),
    );
  } else {
    chart.series.forEach((s, k) => {
      const c = colors[k % colors.length] ?? accent;
      let prev: [number, number] | null = null;
      let last: [number, number, number] | null = null;
      for (let i = 0; i < s.values.length; i++) {
        const v = s.values[i];
        if (v === null || v === undefined) {
          prev = null;
          continue;
        }
        const pt: [number, number] = [plot.x + i * slot + slot / 2, y(v)];
        if (prev) p.line(prev[0], prev[1], pt[0], pt[1], c, 1.5);
        p.circle(pt[0], pt[1], 1.8, c);
        prev = pt;
        last = [pt[0], pt[1], v];
      }
      // Direct annotation of the last point (DESIGN §6.4).
      if (last)
        p.text(formatAmount(last[2], unit), last[0] + 4, last[1] - 4, 50, { ...VALUE, size: 7, color: c });
    });
  }
  categories(p, chart.categories, plot, slot);
  if (chart.series.length > 1)
    legend(
      p,
      chart.series.map((s) => s.name),
      colors,
      plot,
    );
}

/** Draws a chart in `box` (labels below it) and returns its unit. */
export function drawChart(p: Painter, chart: XChart, box: Box, accent: string): Unit {
  if (chart.kind === 'flow') return drawFlow(p, chart, { ...box, y: box.y + 8, h: box.h - 16 }, accent);
  if (chart.kind === 'cascade') {
    return cascade(p, chart, { ...box, y: box.y + 14, h: box.h - 40 });
  }
  series(p, chart, { ...box, y: box.y + 8, h: box.h - 46 }, accent);
  return unitFor(chartAmounts(chart));
}
