import type { ShareChart } from '../../web/src/features/share/snapshot-types';
import { h, s } from './dom';
import { t } from './i18n';

/**
 * Charts of the viewer, drawn in SVG with the tokens of DESIGN §2.3. The
 * values arrive scaled to the chart unit and their labels formatted; this
 * module only places them. Touching a mark shows its exact label in the
 * read-out line (DESIGN §8: no hover needed).
 */
const PAD = { top: 16, right: 12, bottom: 36, left: 48 };

function niceTicks(min: number, max: number): number[] {
  const lo = Math.min(0, min);
  const hi = Math.max(0, max);
  const span = hi - lo || 1;
  const raw = span / 4;
  const mag = 10 ** Math.floor(Math.log10(raw));
  const step = [1, 2, 2.5, 5, 10].map((m) => m * mag).find((x) => x >= raw) ?? raw;
  const ticks: number[] = [];
  for (let v = Math.floor(lo / step) * step; v <= hi + step / 2; v += step)
    ticks.push(Math.round(v * 1e6) / 1e6);
  return ticks;
}

function tickText(v: number): string {
  return new Intl.NumberFormat(document.documentElement.lang === 'en' ? 'en-GB' : 'fr-FR', {
    maximumFractionDigits: 1,
  }).format(v);
}

function short(label: string, max: number): string {
  return label.length > max ? `${label.slice(0, max - 1)}…` : label;
}

interface Mark {
  x: number;
  y: number;
  w: number;
  h: number;
  cls: string;
  readout: string;
  label?: string;
}

/** One chart with its unit, its read-out line and an accessible summary. */
export function renderChart(chart: ShareChart, width: number, height: number): HTMLElement {
  const readout = h('p', { class: 'readout', 'aria-live': 'polite' }, t('chartHint'));
  const plotW = Math.max(120, width - PAD.left - PAD.right);
  const plotH = height - PAD.top - PAD.bottom;
  const svg = s('svg', { viewBox: `0 0 ${width} ${height}`, width, height, role: 'img' });

  let categories: string[];
  let values: number[];
  if (chart.kind === 'cascade') {
    categories = chart.bars.map((b) => b.label);
    values = chart.bars.flatMap((b) => [b.base, b.base + b.value]);
  } else {
    categories = chart.categories;
    values = chart.series.flatMap((x) => x.values.filter((v): v is number => v !== null));
  }
  const ticks = niceTicks(Math.min(...values, 0), Math.max(...values, 0));
  const lo = ticks[0] ?? 0;
  const hi = ticks[ticks.length - 1] ?? 1;
  const y = (v: number) => PAD.top + plotH - ((v - lo) / (hi - lo || 1)) * plotH;
  for (const v of ticks) {
    svg.append(
      s('line', { x1: PAD.left, x2: PAD.left + plotW, y1: y(v), y2: y(v), class: v === 0 ? 'axis' : 'grid' }),
    );
    svg.append(s('text', { x: PAD.left - 6, y: y(v) + 4, class: 'tick', 'text-anchor': 'end' }, tickText(v)));
  }
  const slot = plotW / Math.max(1, categories.length);
  const every = Math.ceil(categories.length / Math.max(1, Math.floor(plotW / 56)));
  categories.forEach((c, i) => {
    if (i % every !== 0) return;
    const x = PAD.left + slot * (i + 0.5);
    svg.append(
      s('text', { x, y: height - PAD.bottom + 16, class: 'tick', 'text-anchor': 'middle' }, short(c, 12)),
    );
  });

  const marks: Mark[] = [];
  if (chart.kind === 'cascade') {
    const tone = { total: 'tone-total', up: 'tone-up', down: 'tone-down' };
    chart.bars.forEach((b, i) => {
      const top = y(b.base + b.value);
      marks.push({
        x: PAD.left + slot * i + slot * 0.18,
        y: top,
        w: slot * 0.64,
        h: Math.max(1, y(b.base) - top),
        cls: tone[b.tone],
        readout: `${b.label} : ${b.text}`,
      });
    });
  } else if (chart.kind === 'bar') {
    const n = chart.series.length;
    chart.series.forEach((ser, si) => {
      ser.values.forEach((v, i) => {
        if (v === null) return;
        const w = (slot * 0.72) / n;
        const top = y(Math.max(0, v));
        marks.push({
          x: PAD.left + slot * i + slot * 0.14 + w * si,
          y: top,
          w,
          h: Math.max(1, Math.abs(y(v) - y(0))),
          cls: `c${(si % 8) + 1}`,
          readout: `${categories[i] ?? ''} · ${ser.name} : ${ser.texts[i] ?? ''}`,
        });
      });
    });
  } else {
    chart.series.forEach((ser, si) => {
      const cls = `c${(si % 8) + 1}`;
      const points = ser.values
        .map((v, i) => (v === null ? null : [PAD.left + slot * (i + 0.5), y(v)]))
        .filter((p): p is number[] => p !== null);
      svg.append(s('polyline', { points: points.map((p) => p.join(',')).join(' '), class: `line ${cls}` }));
      ser.values.forEach((v, i) => {
        if (v === null) return;
        marks.push({
          x: PAD.left + slot * (i + 0.5) - 5,
          y: y(v) - 5,
          w: 10,
          h: 10,
          cls,
          readout: `${categories[i] ?? ''} · ${ser.name} : ${ser.texts[i] ?? ''}`,
          label: 'dot',
        });
      });
    });
  }
  for (const m of marks) {
    const el =
      m.label === 'dot'
        ? s('circle', { cx: m.x + 5, cy: m.y + 5, r: 4, class: `mark ${m.cls}`, tabindex: 0 })
        : s('rect', {
            x: m.x,
            y: m.y,
            width: Math.max(1, m.w),
            height: m.h,
            rx: 2,
            class: `mark ${m.cls}`,
            tabindex: 0,
          });
    el.setAttribute('aria-label', m.readout);
    el.append(s('title', {}, m.readout));
    const show = () => {
      readout.textContent = m.readout;
    };
    el.addEventListener('click', show);
    el.addEventListener('focus', show);
    svg.append(el);
  }
  svg.setAttribute('aria-label', `${chart.unit}`);

  const legend =
    chart.kind === 'cascade' || chart.series.length < 2
      ? null
      : h(
          'ul',
          { class: 'legend' },
          ...chart.series.map((ser, si) =>
            h('li', {}, h('span', { class: `swatch c${(si % 8) + 1}` }), ser.name),
          ),
        );
  return h('figure', { class: 'chart' }, h('p', { class: 'unit' }, chart.unit), svg, legend, readout);
}
