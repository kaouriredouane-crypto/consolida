import type { FlowLink } from '@/backend/generated/FlowLink';

/**
 * Layout of the flow diagram on a slide or a PDF page. ECharts lays the
 * flows out on the screen; the exports draw them with shapes, so they lay
 * them out the same way: columns by depth from the income (nodes aligned
 * left), nodes in the order of the flows, one scale for every column.
 * Presentation only: the amounts come from consolida-core.
 */

export interface FlowBox {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface FlowNode {
  id: string;
  column: number;
  /** Larger of what flows in and what flows out, in cents. */
  value: number;
  x: number;
  y: number;
  w: number;
  h: number;
}

/** One band: from the right side of its source to the left side of its target. */
export interface FlowBand {
  source: string;
  target: string;
  amount: number;
  x0: number;
  y0: number;
  x1: number;
  y1: number;
  /** Thickness, the same at both ends. */
  h: number;
}

export interface FlowLayoutOptions {
  nodeWidth: number;
  gap: number;
  /** Room kept right of the last column for its labels. */
  labelRoom: number;
}

export interface FlowLayout {
  nodes: FlowNode[];
  bands: FlowBand[];
}

/** Depth of every node: the longest path from a node that nothing flows into. */
function columns(ids: string[], links: FlowLink[]): Map<string, number> {
  const depth = new Map(ids.map((id) => [id, 0]));
  // A diagram without cycles settles within as many passes as it has nodes.
  for (let pass = 0; pass < ids.length; pass++) {
    let changed = false;
    for (const l of links) {
      const next = (depth.get(l.source) ?? 0) + 1;
      if (next > (depth.get(l.target) ?? 0)) {
        depth.set(l.target, next);
        changed = true;
      }
    }
    if (!changed) break;
  }
  return depth;
}

export function flowLayout(links: FlowLink[], box: FlowBox, o: FlowLayoutOptions): FlowLayout {
  const drawn = links.filter((l) => l.amount > 0 && l.source !== l.target);
  const ids: string[] = [];
  const seen = new Set<string>();
  for (const l of drawn)
    for (const id of [l.source, l.target])
      if (!seen.has(id)) {
        seen.add(id);
        ids.push(id);
      }
  if (ids.length === 0) return { nodes: [], bands: [] };
  const depth = columns(ids, drawn);
  const inflow = new Map<string, number>();
  const outflow = new Map<string, number>();
  for (const l of drawn) {
    outflow.set(l.source, (outflow.get(l.source) ?? 0) + l.amount);
    inflow.set(l.target, (inflow.get(l.target) ?? 0) + l.amount);
  }
  const value = (id: string) => Math.max(inflow.get(id) ?? 0, outflow.get(id) ?? 0);
  const last = Math.max(...depth.values());
  const byColumn: string[][] = Array.from({ length: last + 1 }, () => []);
  for (const id of ids) byColumn[depth.get(id) ?? 0]?.push(id);
  // One scale for every column: the fullest one fills the height.
  const scale = Math.min(
    ...byColumn
      .filter((c) => c.length > 0)
      .map((c) => {
        const room = box.h - o.gap * (c.length - 1);
        const total = c.reduce((s, id) => s + value(id), 0);
        return total > 0 ? Math.max(room, 0) / total : Infinity;
      }),
  );
  const k = Number.isFinite(scale) ? scale : 0;
  const span = Math.max(box.w - o.labelRoom - o.nodeWidth, 0);
  const nodes = new Map<string, FlowNode>();
  byColumn.forEach((column, c) => {
    let y = box.y;
    for (const id of column) {
      const h = value(id) * k;
      nodes.set(id, {
        id,
        column: c,
        value: value(id),
        x: box.x + (last === 0 ? 0 : (span * c) / last),
        y,
        w: o.nodeWidth,
        h,
      });
      y += h + o.gap;
    }
  });
  // Bands leave and reach their nodes stacked, in the order of the flows.
  const outAt = new Map<string, number>();
  const inAt = new Map<string, number>();
  const bands: FlowBand[] = [];
  for (const l of drawn) {
    const s = nodes.get(l.source);
    const t = nodes.get(l.target);
    if (!s || !t) continue;
    const h = l.amount * k;
    const so = outAt.get(s.id) ?? 0;
    const ti = inAt.get(t.id) ?? 0;
    outAt.set(s.id, so + h);
    inAt.set(t.id, ti + h);
    bands.push({
      source: l.source,
      target: l.target,
      amount: l.amount,
      x0: s.x + s.w,
      y0: s.y + so,
      x1: t.x,
      y1: t.y + ti,
      h,
    });
  }
  return { nodes: [...nodes.values()], bands };
}

/** Kind of a node, for its colour: income, management balance or charge. */
export function flowTone(id: string): 'income' | 'balance' | 'charge' {
  if (id === 'INCOME') return 'income';
  return id.startsWith('S:') ? 'balance' : 'charge';
}
