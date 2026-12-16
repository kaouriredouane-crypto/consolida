import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import * as XLSX from 'xlsx';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { PedagogyExport } from '@/backend/generated/PedagogyExport';
import { buildTemplate } from '@/features/import/templates/templates';
import { writeTemplate } from '@/features/import/templates/write-template';
import { IMPORT_KINDS as KINDS } from '@/features/import/wizard/store';
import { writeExport } from '@/features/pedagogy/export/write-export';
import { bps, int, money, qty, text, type XPage } from './document';
import { FORBIDDEN_XML, misplaced, xmlParts } from './ooxml-check';
import { writePdf } from './write-pdf';
import { writePptx } from './write-pptx';
import { writeXlsx } from './write-xlsx';

/**
 * Hostile data (control characters from an imported label, unpaired
 * surrogates, 40 000-character text, out-of-range numbers, an empty
 * view, a formula-like label, ampersands and quotes in the holding name):
 * every format must still produce a file that Office opens.
 */
const tr = (k: string, v?: Record<string, string>) => `[${k}]${v ? JSON.stringify(v) : ''}`;
const ctx: ExportContext = {
  holdingName: 'UPM & Cie <"Groupe"> \u000b',
  currency: 'MAD',
  accent: '#1F3A5C',
  logo: null,
  author: 'Administrateur groupe',
  generatedAt: '2026-12-15T10:00:00Z',
  maskNames: false,
  aliases: {},
};
const ctl = 'Lib\u0001ellé\u000b avec\u0008 contrôle\u001f _x000D_ \uFFFE fin \uD800';
const pages: XPage[] = [
  {
    page: 'SUMMARY',
    title: 'Synthèse pour la direction',
    sheets: [
      {
        name: "'Atlas' : résumé/[1]",
        title: 'Très long titre '.repeat(400),
        subtitle: ctl,
        source: ctl,
        header: ['Entité', 'Budget', 'Réalisé', 'Écart %', 'Qté', 'N'],
        labelCols: 1,
        rows: [
          [text(ctl), money(9_007_199_254_740_991), money(-1), bps(123_456_789), qty(NaN), int(Infinity)],
          [text('x'.repeat(40_000)), money(0), money(null), bps(null), qty(12_345), int(-3)],
        ],
        bold: [1],
        chart: { kind: 'bar', categories: [ctl, 'B'], series: [{ name: ctl, values: [1, null] }] },
      },
      {
        name: "'Atlas' : résumé/[1]",
        title: '',
        subtitle: '',
        source: '',
        header: [],
        labelCols: 0,
        rows: [],
      },
      {
        name: '',
        title: 't',
        subtitle: 's',
        source: 'src',
        header: ['A'],
        labelCols: 1,
        rows: [[text('=SUM(A1)')]],
        chart: { kind: 'line', categories: ['Jan', 'Fév'], series: [{ name: 'R', values: [100, 200] }] },
      },
    ],
  },
];

/** Every XML part is free of forbidden characters; sheets are in schema order. */
function expectOpenable(bytes: Uint8Array) {
  const parts = xmlParts(bytes);
  expect(parts.size).toBeGreaterThan(0);
  for (const [path, xml] of parts) {
    expect(FORBIDDEN_XML.test(xml), path).toBe(false);
    if (/worksheets\/sheet\d+\.xml$/.test(path)) {
      expect(misplaced(xml), path).toEqual([]);
      // Text lives in the shared strings: `t="str"` marks a formula result,
      // which Excel may refuse for a long text without its formula.
      expect(xml, path).not.toContain('t="str"');
    }
  }
  return parts;
}

describe('exports survive hostile data', () => {
  it('Excel: valid package, cells cut to the Excel limit, sheet names cleaned', async () => {
    const bytes = await writeXlsx(pages, ctx, tr);
    expectOpenable(bytes);
    const wb = XLSX.read(bytes, { type: 'array' });
    expect(wb.SheetNames.every((n) => n.length > 0 && n.length <= 31 && !/^'|'$/.test(n))).toBe(true);
    for (const ws of Object.values(wb.Sheets)) {
      for (const [ref, cell] of Object.entries(ws)) {
        if (ref.startsWith('!')) continue;
        const c = cell as XLSX.CellObject;
        expect(c.f).toBeUndefined();
        if (typeof c.v === 'string') expect(c.v.length).toBeLessThanOrEqual(32_767);
        if (typeof c.v === 'number') expect(Number.isFinite(c.v)).toBe(true);
      }
    }
  });

  it('PowerPoint: presentation part as pptxgenjs writes it, two axes per plot', async () => {
    const parts = expectOpenable(await writePptx(pages, ctx, tr));
    const pres = [...parts].find(([p]) => p.endsWith('ppt/presentation.xml'))?.[1] ?? '';
    // Moving the notes master list before the slide list, as the schema
    // orders it, made PowerPoint refuse every file (owner's trial,
    // 16/12/2026): the presentation part is left as pptxgenjs writes it.
    expect(pres.indexOf('<p:notesMasterIdLst')).toBeGreaterThan(pres.indexOf('</p:sldIdLst>'));
    const charts = [...parts].filter(([p]) => /charts\/chart\d+\.xml$/.test(p));
    expect(charts.length).toBeGreaterThan(0);
    for (const [path, xml] of charts) {
      for (const plot of xml.match(/<c:(barChart|lineChart)>[\s\S]*?<\/c:\1>/g) ?? []) {
        expect((plot.match(/<c:axId /g) ?? []).length, path).toBe(2);
        if (plot.startsWith('<c:lineChart')) {
          expect(plot, path).toMatch(/^<c:lineChart><c:grouping /);
          expect(plot, path).not.toContain('invertIfNegative');
        }
      }
    }
  });

  it('PDF: written quickly even with a 40 000-character word', async () => {
    const font = (w: number) =>
      readFileSync(`node_modules/@fontsource/inter/files/inter-latin-${w}-normal.woff`);
    const start = Date.now();
    const bytes = await writePdf(pages, ctx, tr, {
      regular: font(400),
      bold: font(600),
      title: readFileSync(
        'node_modules/@fontsource/source-serif-4/files/source-serif-4-latin-600-normal.woff',
      ),
    });
    expect(Date.now() - start).toBeLessThan(15_000);
    expect(new TextDecoder().decode(bytes.slice(0, 5))).toBe('%PDF-');
  }, 30_000);

  it('data workbooks (pedagogy export, import templates) are styled and valid', async () => {
    const book: PedagogyExport = {
      kind: 'STATISTICAL',
      source: 'Budget & Santé <v2>.xlsx',
      sheets: [
        {
          key: 'summary',
          header: [
            { t: 'LABEL', v: 'cols.program' },
            { t: 'LABEL', v: 'cols.fullCost' },
          ],
          rows: [
            [
              { t: 'TEXT', v: ctl },
              { t: 'MONEY', v: -1_000_050 },
            ],
          ],
        },
        { key: 'summary', header: [], rows: [] },
      ],
    };
    const parts = expectOpenable(await writeExport(book, (k) => `[${k}]`));
    expect(parts.get('/xl/styles.xml') ?? [...parts].find(([p]) => p.endsWith('styles.xml'))?.[1]).toContain(
      'patternType="solid"',
    );
    for (const kind of KINDS) {
      const tpl = buildTemplate(kind, (k) => `[${k}]`, {
        structure: undefined,
        settings: undefined,
        currency: 'MAD',
        lang: 'fr',
      });
      const bytes = await writeTemplate(tpl);
      expectOpenable(bytes);
      const wb = XLSX.read(bytes, { type: 'array' });
      expect(wb.SheetNames).toHaveLength(2);
    }
  });
});
