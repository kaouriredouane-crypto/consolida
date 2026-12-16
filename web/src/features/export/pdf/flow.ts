import { formatAmount, type Unit } from '@/lib/format';
import type { XChart } from '../document';
import { flowLayout, flowTone } from '../flow-layout';
import { GRAPHITE, INK, PAPER, TEXT_2, TEXT_3 } from '../pptx/palette';
import { unitFor } from '../pptx/units';
import type { Painter } from './painter';

type FlowChart = Extract<XChart, { kind: 'flow' }>;

interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

const f = (v: number) => v.toFixed(2);
const NAME = { size: 7.5, color: TEXT_2 };
const VALUE = { size: 7.5, color: INK, bold: true };

/**
 * « Le flux du résultat » as vector shapes, coloured as on the screen:
 * balances in the accent, the income in graphite, the charges in light ink.
 */
export function drawFlow(p: Painter, chart: FlowChart, box: Box, accent: string): Unit {
  const unit = unitFor(chart.links.map((l) => l.amount));
  const { nodes, bands } = flowLayout(chart.links, box, { nodeWidth: 7, gap: 11, labelRoom: 165 });
  for (const b of bands) {
    const h = Math.max(b.h, 0.4);
    const mid = (b.x0 + b.x1) / 2;
    const d =
      `M ${f(b.x0)} ${f(b.y0)} C ${f(mid)} ${f(b.y0)} ${f(mid)} ${f(b.y1)} ${f(b.x1)} ${f(b.y1)} ` +
      `L ${f(b.x1)} ${f(b.y1 + h)} C ${f(mid)} ${f(b.y1 + h)} ${f(mid)} ${f(b.y0 + h)} ${f(b.x0)} ${f(b.y0 + h)} Z`;
    const toBalance = flowTone(b.target) === 'balance';
    p.path(d, toBalance ? accent : TEXT_3, toBalance ? 0.32 : 0.18);
  }
  for (const n of nodes) {
    const tone = flowTone(n.id);
    p.rect(
      n.x,
      n.y,
      n.w,
      Math.max(n.h, 0.6),
      tone === 'balance' ? accent : tone === 'income' ? GRAPHITE : TEXT_3,
    );
  }
  // Labels last, on a paper halo, so that the bands never cross them.
  for (const n of nodes) {
    const x = n.x + n.w + 4;
    const room = 160;
    const amount = ` ${formatAmount(n.value, unit)}`;
    const aw = p.width(amount, VALUE);
    const name = p.fit(chart.labels[n.id] ?? n.id, room - aw, NAME);
    const nw = p.width(name, NAME);
    const y = n.y + Math.max(n.h, 0.6) / 2 - 4.5;
    p.rect(x - 1.5, y - 1, nw + aw + 3, 10, PAPER);
    p.text(name, x, y, nw + 1, NAME);
    p.text(amount, x + nw, y, aw + 1, VALUE);
  }
  return unit;
}
