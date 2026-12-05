import JSZip from 'jszip';
import { describe, expect, it } from 'vitest';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { cascadeGeometry, cascadeRange } from '@/components/charts/waterfall-geometry';
import { money, text, type XPage } from './document';
import { patchChartXml } from './pptx/patch';
import { tableChunks } from './pptx/table';
import { plotted, unitFor } from './pptx/units';
import { planSlides, writePptx } from './write-pptx';

const tr = (k: string, v?: Record<string, string>) => `[${k}${v ? `:${Object.values(v).join(',')}` : ''}]`;
const ctx: ExportContext = {
  holdingName: 'Groupe Atlas & Santé',
  currency: 'MAD',
  accent: '#0f766e',
  logo: null,
  author: 'U02',
  generatedAt: '2026-12-05T10:30:00Z',
  maskNames: true,
  aliases: {},
};
const steps = [
  { kind: 'START' as const, amount: 100_000_000_00 },
  { kind: 'DELTA' as const, amount: 5_000_000_00 },
  { kind: 'DELTA' as const, amount: -2_000_000_00 },
  { kind: 'END' as const, amount: 103_000_000_00 },
];
const page: XPage = {
  page: 'BRIDGE',
  title: 'Cascade des écarts',
  sheets: [
    {
      name: 'Par poste',
      title: 'Le résultat dépasse le budget de 3 M MAD',
      subtitle: 'Résultat, MAD',
      source: 'Source : Consolida',
      header: ['Étape', 'Montant'],
      rows: steps.map((s) => [text('x'), money(s.amount)]),
      labelCols: 1,
      chart: { kind: 'cascade', labels: ['Budget', 'Ventes', 'Achats', 'Réalisé'], steps },
    },
    {
      name: 'Détail',
      title: 'Détail',
      subtitle: 'Montants, MAD',
      source: 'Source : Consolida',
      header: ['Poste', 'Budget'],
      rows: Array.from({ length: 20 }, (_, i) => [text(`Poste ${i}`), money(i * 1_000_000_00)]),
      labelCols: 1,
      bold: [19],
    },
  ],
};

describe('pptx export', () => {
  it('places every effect of a cascade from the running level', () => {
    const bars = cascadeGeometry(steps);
    expect(bars.map((b) => [b.base, b.value, b.tone])).toEqual([
      [0, 100_000_000_00, 'total'],
      [100_000_000_00, 5_000_000_00, 'up'],
      [103_000_000_00, 2_000_000_00, 'down'],
      [0, 103_000_000_00, 'total'],
    ]);
    const range = cascadeRange(steps, bars, true);
    expect(range.min).toBeGreaterThan(0);
    expect(range.min).toBeLessThan(100_000_000_00);
  });

  it('chooses a short unit and splits long tables', () => {
    expect(unitFor([12_345_00])).toBe('MAD');
    expect(unitFor([-250_000_00])).toBe('kMAD');
    expect(unitFor([47_100_000_00])).toBe('MMAD');
    expect(plotted(47_150_000_00, 'MMAD')).toBe(47.2);
    expect(plotted(null, 'kMAD')).toBeNull();
    expect(tableChunks(0)).toEqual([[]]);
    expect(tableChunks(20).map((c) => c.length)).toEqual([14, 6]);
    expect(planSlides([page]).map((s) => [s.sheet.name, s.part, s.parts])).toEqual([
      ['Par poste', 1, 1],
      ['Détail', 1, 2],
      ['Détail', 2, 2],
    ]);
    const detail = page.sheets[1];
    if (!detail) throw new Error('fixture');
    const short = { ...page, sheets: [{ ...detail, deckRows: [0, 5, 19] }] };
    expect(planSlides([short]).map((p) => p.rows)).toEqual([[0, 5, 19]]);
  });

  it('hides the base labels, brackets the decreases and drops empty points', () => {
    const ser = (fill: string, fmt: string) =>
      `<c:ser><c:spPr>${fill}</c:spPr><c:dLbls><c:numFmt formatCode="${fmt}" sourceLinked="0"/></c:dLbls></c:ser>`;
    const xml = patchChartXml(
      ser('<a:noFill/>', 'x') +
        ser('<a:solidFill><a:srgbClr val="C2362B"/></a:solidFill>', '#,##0.0') +
        '<c:pt idx="3"><c:v></c:v></c:pt><c:pt idx="4"><c:v>2</c:v></c:pt>',
    );
    expect(xml).toContain('<c:dLbls><c:delete val="1"/></c:dLbls>');
    expect(xml).toContain('formatCode="(#,##0.0);(#,##0.0);;"');
    expect(xml).not.toContain('<c:v></c:v>');
    expect(xml).toContain('<c:pt idx="4"><c:v>2</c:v></c:pt>');
  });

  it('writes a cover, a native chart and a table continued on a second slide', async () => {
    const bytes = await writePptx([page], ctx, tr);
    const zip = await JSZip.loadAsync(bytes);
    const slides = Object.keys(zip.files).filter((n) => /^ppt\/slides\/slide\d+\.xml$/.test(n));
    expect(slides).toHaveLength(4);
    const charts = Object.keys(zip.files).filter((n) => /^ppt\/charts\/chart\d+\.xml$/.test(n));
    expect(charts).toHaveLength(1);
    const chart = (await zip.file(charts[0] ?? '')?.async('string')) ?? '';
    expect(chart).toContain('<c:dLbls><c:delete val="1"/></c:dLbls>');
    expect(chart).toContain('<c:grouping val="stacked"/>');
    const read = async (n: number) => (await zip.file(`ppt/slides/slide${n}.xml`)?.async('string')) ?? '';
    expect(await read(1)).toContain('Groupe Atlas &amp; Santé');
    // Metadata stays well-formed XML (pptxgenjs does not escape the company).
    expect(await zip.file('docProps/app.xml')?.async('string')).toContain(
      '<Company>Groupe Atlas &amp; Santé</Company>',
    );
    expect(await read(2)).toContain('Le résultat dépasse le budget de 3 M MAD');
    expect(await read(2)).toContain('0F766E');
    expect(await read(4)).toContain('[export.continued]');
    expect(await read(3)).toContain('<a:tbl>');
    // 19 M MAD on the last slide, in k MAD as stated above the table.
    expect(await read(4)).toContain('<a:t>19 000</a:t>');
    expect(await read(4)).toContain('[units.kMAD]');
  });
});
