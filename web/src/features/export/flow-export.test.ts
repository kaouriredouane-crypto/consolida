import JSZip from 'jszip';
import { describe, expect, it } from 'vitest';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { money, text, type XPage, type XSheet } from './document';
import { flowLayout, flowTone } from './flow-layout';
import { writePptx } from './write-pptx';

const tr = (k: string, v?: Record<string, string>) => `[${k}${v ? `:${Object.values(v).join(',')}` : ''}]`;
const ctx: ExportContext = {
  holdingName: 'Groupe Démo',
  currency: 'MAD',
  accent: '#1f3a5c',
  logo: null,
  author: 'U01',
  generatedAt: '2026-12-16T10:00:00Z',
  maskNames: true,
  aliases: {},
};
// Income → charges and balances, as consolida-core returns them (cents).
const links = [
  { source: 'INCOME', target: 'F:PURCHASES', amount: 30_000_000_00 },
  { source: 'INCOME', target: 'S:VALUE_ADDED', amount: 70_000_000_00 },
  { source: 'S:VALUE_ADDED', target: 'F:STAFF', amount: 40_000_000_00 },
  { source: 'S:VALUE_ADDED', target: 'S:EBITDA', amount: 30_000_000_00 },
  { source: 'S:EBITDA', target: 'S:NET', amount: 30_000_000_00 },
];
const labels = {
  INCOME: 'Total des produits',
  'F:PURCHASES': 'Achats consommés',
  'S:VALUE_ADDED': 'Valeur ajoutée',
  'F:STAFF': 'Charges de personnel',
  'S:EBITDA': 'EBE',
  'S:NET': 'Résultat net',
};
const box = { x: 0, y: 0, w: 1000, h: 400 };

describe('flow diagram of the exports', () => {
  it('lays the flows out by depth, one scale for every column, bands stacked on their nodes', () => {
    const { nodes, bands } = flowLayout(links, box, { nodeWidth: 8, gap: 10, labelRoom: 150 });
    const node = (id: string) => nodes.find((n) => n.id === id);
    expect(nodes.map((n) => [n.id, n.column])).toEqual([
      ['INCOME', 0],
      ['F:PURCHASES', 1],
      ['S:VALUE_ADDED', 1],
      ['F:STAFF', 2],
      ['S:EBITDA', 2],
      ['S:NET', 3],
    ]);
    // Column 1 is the fullest (two nodes): it fills the height, gap included.
    const purchases = node('F:PURCHASES');
    const added = node('S:VALUE_ADDED');
    expect((purchases?.h ?? 0) + (added?.h ?? 0) + 10).toBeCloseTo(400, 6);
    expect(node('INCOME')?.h).toBeCloseTo(390, 6);
    // Last column at the right edge, less the room for its labels.
    expect(node('S:NET')?.x).toBeCloseTo(1000 - 150 - 8, 6);
    // Every band leaves its source where the previous one ended.
    const fromAdded = bands.filter((b) => b.source === 'S:VALUE_ADDED');
    expect(fromAdded[0]?.y0).toBeCloseTo(added?.y ?? NaN, 6);
    expect(fromAdded[1]?.y0).toBeCloseTo((added?.y ?? 0) + (fromAdded[0]?.h ?? 0), 6);
    const thickness = fromAdded.reduce((s, b) => s + b.h, 0);
    expect(thickness).toBeCloseTo(added?.h ?? NaN, 6);
    expect(flowTone('INCOME')).toBe('income');
    expect(flowTone('S:NET')).toBe('balance');
    expect(flowTone('F:STAFF')).toBe('charge');
  });

  it('draws nothing for no flow and ignores empty ones', () => {
    expect(flowLayout([], box, { nodeWidth: 8, gap: 10, labelRoom: 150 })).toEqual({ nodes: [], bands: [] });
    const one = flowLayout([...links, { source: 'S:NET', target: 'F:TAX', amount: 0 }], box, {
      nodeWidth: 8,
      gap: 10,
      labelRoom: 150,
    });
    expect(one.nodes.some((n) => n.id === 'F:TAX')).toBe(false);
  });

  it('writes the flows as shapes on their own figure, after both cascades as one figure', async () => {
    const cascade = (name: string, continues?: boolean): XSheet => ({
      name,
      title: 'Cascade',
      subtitle: 's',
      source: 'src',
      header: ['Étape', 'Montant'],
      rows: [[text('a'), money(1)]],
      labelCols: 1,
      ...(continues ? { continues } : {}),
      chart: {
        kind: 'cascade',
        labels: ['Budget', 'Réalisé'],
        steps: [
          { kind: 'START', amount: 100_00 },
          { kind: 'END', amount: 120_00 },
        ],
      },
    });
    const flows: XSheet = {
      name: 'Flux',
      title: 'Où va chaque dirham',
      subtitle: 's',
      source: 'src',
      header: ['De', 'Vers', 'Montant'],
      rows: links.map((l) => [text(l.source), text(l.target), money(l.amount)]),
      labelCols: 2,
      chart: { kind: 'flow', links, labels },
    };
    const pages: XPage[] = [
      { page: 'SUMMARY', title: 'Synthèse', sheets: [cascade('Ligne'), cascade('Entité', true), flows] },
    ];
    const zip = await JSZip.loadAsync(await writePptx(pages, ctx, tr));
    const slides = Object.keys(zip.files).filter((f) => /^ppt\/slides\/slide\d+\.xml$/.test(f));
    const xml = await Promise.all(
      slides
        .sort((a, b) => a.localeCompare(b, 'en', { numeric: true }))
        .map((f) => zip.file(f)?.async('string')),
    );
    const flowSlide = xml.find((x) => x?.includes('<a:custGeom>')) ?? '';
    expect(flowSlide).toContain('Où va chaque dirham');
    expect(flowSlide.match(/<a:custGeom>/g)).toHaveLength(links.length);
    expect(flowSlide).toContain('Charges de personnel');
    expect(flowSlide).toContain('[EXPORT.PDF.FIGURE:2]');
    // A paragraph has a single property element, before its runs.
    for (const [p] of flowSlide.matchAll(/<a:p>.*?<\/a:p>/g))
      expect(p.match(/<a:pPr/g)?.length ?? 0).toBeLessThan(2);
    const cascades = xml.filter((x) => x?.includes('<c:chart '));
    expect(cascades[0]).toContain('[EXPORT.PDF.FIGURE:1]<');
    expect(cascades[1]).toContain('[EXPORT.PDF.FIGURE:1] [EXPORT.CONTINUED]');
  });
});
