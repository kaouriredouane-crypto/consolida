import type PptxGenJS from 'pptxgenjs';
import { formatAmount, type Unit } from '@/lib/format';
import type { XChart } from '../document';
import { flowLayout, flowTone, type FlowBand } from '../flow-layout';
import { FONT, GRAPHITE, INK, TEXT_2, TEXT_3 } from './palette';
import { unitFor } from './units';

type FlowChart = Extract<XChart, { kind: 'flow' }>;

interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** Rounded to the EMU-friendly thousandth of an inch. */
const r3 = (v: number) => Math.round(v * 1000) / 1000;

/** The longest label kept beside a node (the full name stays in the table). */
const short = (s: string) => (s.length > 34 ? `${s.slice(0, 33).trimEnd()}…` : s);

/** One band as a free-form shape: two curves joined by the node sides. */
function band(slide: PptxGenJS.Slide, b: FlowBand, color: string, transparency: number) {
  const top = Math.min(b.y0, b.y1);
  const w = b.x1 - b.x0;
  const h = Math.max(b.y0, b.y1) + b.h - top;
  if (!(w > 0) || !(h > 0)) return;
  const thick = Math.max(b.h, 0.01);
  const y0 = b.y0 - top;
  const y1 = b.y1 - top;
  const mid = w / 2;
  slide.addShape('custGeom' as PptxGenJS.SHAPE_NAME, {
    x: r3(b.x0),
    y: r3(top),
    w: r3(w),
    h: r3(h),
    fill: { color, transparency },
    line: { type: 'none' },
    points: [
      { x: 0, y: r3(y0) },
      { x: r3(w), y: r3(y1), curve: { type: 'cubic', x1: r3(mid), y1: r3(y0), x2: r3(mid), y2: r3(y1) } },
      { x: r3(w), y: r3(y1 + thick) },
      {
        x: 0,
        y: r3(y0 + thick),
        curve: { type: 'cubic', x1: r3(mid), y1: r3(y1 + thick), x2: r3(mid), y2: r3(y0 + thick) },
      },
      { close: true },
    ],
  });
}

/**
 * Draws « Le flux du résultat » with shapes (PowerPoint has no flow chart
 * type), coloured as on the screen: balances in the accent, the income in
 * graphite, the charges in light ink. Returns the unit of the labels.
 */
export function addFlow(
  pptx: PptxGenJS,
  slide: PptxGenJS.Slide,
  chart: FlowChart,
  box: Box,
  accent: string,
): Unit {
  const unit = unitFor(chart.links.map((l) => l.amount));
  const area = { x: box.x, y: box.y + 0.1, w: box.w, h: box.h - 0.2 };
  const { nodes, bands } = flowLayout(chart.links, area, { nodeWidth: 0.1, gap: 0.26, labelRoom: 2.3 });
  const colorOf = (id: string) => {
    const tone = flowTone(id);
    return tone === 'balance' ? accent : tone === 'income' ? GRAPHITE : TEXT_3;
  };
  for (const b of bands) {
    const toBalance = flowTone(b.target) === 'balance';
    band(slide, b, toBalance ? accent : TEXT_3, toBalance ? 68 : 82);
  }
  for (const n of nodes) {
    slide.addShape(pptx.ShapeType.rect, {
      x: r3(n.x),
      y: r3(n.y),
      w: r3(n.w),
      h: r3(Math.max(n.h, 0.01)),
      fill: { color: colorOf(n.id) },
      line: { type: 'none' },
    });
    slide.addText(
      [
        // Two paragraphs, name then amount, as on the screen (runs of one
        // paragraph come out of pptxgenjs with a misplaced paragraph property).
        { text: short(chart.labels[n.id] ?? n.id), options: { color: TEXT_2, breakLine: true } },
        { text: formatAmount(n.value, unit), options: { color: INK, bold: true } },
      ],
      {
        x: r3(n.x + n.w + 0.06),
        y: r3(n.y + n.h / 2 - 0.15),
        w: 2.2,
        h: 0.3,
        fontFace: FONT,
        fontSize: 8,
        valign: 'middle',
        margin: 0,
      },
    );
  }
  return unit;
}
