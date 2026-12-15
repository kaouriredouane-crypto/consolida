import JSZip from 'jszip';
import { describe, expect, it } from 'vitest';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { cascadeGeometry, cascadeRange } from '@/components/charts/waterfall-geometry';
import { money, text, type XPage } from './document';
import { patchChartXml } from './pptx/patch';
import { tableChunks } from './pptx/table';
import { plotted, unitFor } from './pptx/units';
import { deckOutline, planSlides, writePptx } from './write-pptx';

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
        ser('<a:solidFill><a:srgbClr val="A8321D"/></a:solidFill>', '#,##0.0') +
        '<c:pt idx="3"><c:v></c:v></c:pt><c:pt idx="4"><c:v>2</c:v></c:pt>',
    );
    expect(xml).toContain('<c:dLbls><c:delete val="1"/></c:dLbls>');
    expect(xml).toContain('formatCode="(#,##0.0);(#,##0.0);;"');
    expect(xml).not.toContain('<c:v></c:v>');
    expect(xml).toContain('<c:pt idx="4"><c:v>2</c:v></c:pt>');
  });

  it('writes a cover, an executive summary, a native chart and a table continued on a second slide', async () => {
    const bytes = await writePptx([page], ctx, tr);
    const zip = await JSZip.loadAsync(bytes);
    const slides = Object.keys(zip.files).filter((n) => /^ppt\/slides\/slide\d+\.xml$/.test(n));
    expect(slides).toHaveLength(5);
    const charts = Object.keys(zip.files).filter((n) => /^ppt\/charts\/chart\d+\.xml$/.test(n));
    expect(charts).toHaveLength(1);
    const chart = (await zip.file(charts[0] ?? '')?.async('string')) ?? '';
    expect(chart).toContain('<c:dLbls><c:delete val="1"/></c:dLbls>');
    expect(chart).toContain('<c:grouping val="stacked"/>');
    // Start and end of the cascade in ink, as on the screen (DESIGN §6.6).
    expect(chart).toContain('18160F');
    const read = async (n: number) => (await zip.file(`ppt/slides/slide${n}.xml`)?.async('string')) ?? '';
    // Cover on the paper of the application (decided by the owner on
    // 15/12/2026), kicker in lie-de-vin, with the confidential mention.
    expect(await read(1)).toContain('GROUPE ATLAS &amp; SANTÉ');
    expect(await read(1)).toContain('<a:srgbClr val="F4EFE5"/>');
    expect(await read(1)).toContain('7A2E1F');
    expect(await read(1)).toContain('[EXPORT.DELIVERABLE.CONFIDENTIAL]');
    // Metadata stays well-formed XML (pptxgenjs does not escape the company).
    expect(await zip.file('docProps/app.xml')?.async('string')).toContain(
      '<Company>Groupe Atlas &amp; Santé</Company>',
    );
    // Executive summary: every message title with its page.
    const summary = await read(2);
    expect(summary).toContain('[export.deliverable.summaryTitle]');
    expect(summary).toContain('Le résultat dépasse le budget de 3 M MAD');
    expect(summary).toContain('[export.deliverable.pageRef:3]');
    expect(summary).toContain('[export.deliverable.pageRef:4]');
    // Message title in a serif, tracker naming the page and the view.
    expect(await read(3)).toContain('Le résultat dépasse le budget de 3 M MAD');
    expect(await read(3)).toContain('Georgia');
    expect(await read(3)).toContain('CASCADE DES ÉCARTS · PAR POSTE');
    expect(await read(5)).toContain('[export.continued]');
    expect(await read(5)).toContain('2/2');
    expect(await read(4)).toContain('<a:tbl>');
    // 19 M MAD on the last slide, in k MAD as stated above the table.
    expect(await read(5)).toMatch(/<a:t>19\s000<\/a:t>/);
    expect(await read(5)).toContain('[units.kMAD]');
    expect(await read(5)).toContain('[export.deliverable.confidential]');
  });

  it('numbers the summary after the dividers of a multi-page deck', () => {
    const second: XPage = {
      ...page,
      title: 'Autre page',
      sheets: [page.sheets[0] as XPage['sheets'][number]],
    };
    const outline = deckOutline([page, second], planSlides([page, second]));
    expect(outline.withSummary).toBe(true);
    expect(outline.withDividers).toBe(true);
    // Cover 1, summary 2, divider 3, chart 4, table 5-6, divider 7, chart 8.
    expect(outline.items.map((i) => i.page)).toEqual([4, 5, 8]);
    // Same message twice: told apart by the view name.
    expect(outline.items[0]?.title).toBe('Le résultat dépasse le budget de 3 M MAD — Par poste');
    expect(outline.items[2]?.title).toBe('Le résultat dépasse le budget de 3 M MAD — Par poste');
    expect(outline.items[1]?.title).toBe('Détail');
  });
});
