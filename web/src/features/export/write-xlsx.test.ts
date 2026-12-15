import { describe, expect, it } from 'vitest';
import * as XLSX from 'xlsx';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { bps, money, neutralise, text, type XPage } from './document';
import { fileName, paneXml, sheetName, writeXlsx } from './write-xlsx';

const tr = (k: string) => `[${k}]`;
/** Children of a worksheet, in the order of ECMA-376 §18.3.1.99. */
const SCHEMA = [
  'sheetPr',
  'dimension',
  'sheetViews',
  'sheetFormatPr',
  'cols',
  'sheetData',
  'sheetCalcPr',
  'sheetProtection',
  'protectedRanges',
  'scenarios',
  'autoFilter',
  'sortState',
  'dataConsolidate',
  'customSheetViews',
  'mergeCells',
  'phoneticPr',
  'conditionalFormatting',
  'dataValidations',
  'hyperlinks',
  'printOptions',
  'pageMargins',
  'pageSetup',
  'headerFooter',
  'rowBreaks',
  'colBreaks',
  'customProperties',
  'cellWatches',
  'ignoredErrors',
  'smartTags',
  'drawing',
  'legacyDrawing',
  'legacyDrawingHF',
  'drawingHF',
  'picture',
  'oleObjects',
  'controls',
  'webPublishItems',
  'tableParts',
  'extLst',
];
/** Names of the direct children of the root element. */
function topLevel(xml: string): string[] {
  const body = xml.slice(xml.indexOf('>', xml.indexOf('<worksheet')) + 1, xml.lastIndexOf('</worksheet>'));
  const names: string[] = [];
  let depth = 0;
  for (const m of body.matchAll(/<(\/?)([A-Za-z]+)[^>]*?(\/?)>/g)) {
    if (m[1]) depth -= 1;
    else {
      if (depth === 0) names.push(m[2] ?? '');
      if (!m[3]) depth += 1;
    }
  }
  return names;
}
const ctx: ExportContext = {
  holdingName: 'Groupe Atlas & Cie',
  currency: 'MAD',
  accent: null,
  logo: null,
  author: 'U02',
  generatedAt: '2026-12-05T10:30:00Z',
  maskNames: true,
  aliases: {},
};
const page: XPage = {
  page: 'PNL',
  title: 'Compte de résultat',
  sheets: [
    {
      name: 'Compte de résultat',
      title: 'Le résultat dépasse le budget',
      subtitle: 'Montants, MAD',
      source: 'Source : Consolida',
      header: ['Poste', 'Budget', 'Écart %'],
      rows: [
        [text('=HYPERLINK("x")'), money(123_456_78), bps(-310)],
        [text('Chiffre'), money(-50), bps(null)],
      ],
      labelCols: 1,
    },
  ],
};

describe('xlsx export', () => {
  it('neutralises what a spreadsheet would read as a formula', () => {
    for (const s of ['=1+1', '+1', '-2', '@SUM(A1)', '\tx', '\rx']) expect(neutralise(s)).toBe(`'${s}`);
    expect(neutralise('Loyers')).toBe('Loyers');
  });

  it('keeps sheet names short, valid and unique', () => {
    const used = new Set<string>();
    expect(sheetName('Écarts: budget / réalisé [cumul]', used)).toBe('Écarts budget réalisé cumul');
    expect(sheetName('x'.repeat(40), used)).toHaveLength(31);
    expect(sheetName('x'.repeat(40), used)).toBe(`${'x'.repeat(29)} 2`);
    expect(sheetName("'Atlas'", used)).toBe('Atlas');
  });

  it('names the file after the holding, the page and the date', () => {
    expect(fileName('Groupe Atlas', 'Compte de résultat', '2026-12-05T10:30:00Z', 'xlsx')).toBe(
      'Groupe_Atlas_Compte_de_resultat_2026-12-05.xlsx',
    );
  });

  it('writes values with formats, never formulas, under the title, subtitle and source', async () => {
    const wb = XLSX.read(await writeXlsx([page], ctx, tr), { type: 'array', cellStyles: true });
    expect(wb.SheetNames).toEqual(['export.deliverable.agenda', 'Compte de résultat']);
    const ws = wb.Sheets['Compte de résultat'];
    // Column A is a margin; title block, then the table from row 6.
    expect(ws?.['B1']?.v).toBe('GROUPE ATLAS & CIE · COMPTE DE RÉSULTAT');
    expect(ws?.['B2']?.v).toBe('Le résultat dépasse le budget');
    expect(ws?.['B3']?.v).toBe('Montants, MAD');
    expect(ws?.['B6']?.v).toBe('Poste');
    expect(ws?.['B7']?.v).toBe('\'=HYPERLINK("x")');
    expect(ws?.['B7']?.f).toBeUndefined();
    expect(ws?.['C7']?.v).toBe(123456.78);
    // Negatives in parentheses, zero as a dash.
    expect(ws?.['C7']?.z).toBe('#,##0;(#,##0);"–"');
    expect(ws?.['D7']?.v).toBeCloseTo(-0.031);
    expect(ws?.['D7']?.z).toBe('0.0%;(0.0%);"–"');
    expect(ws?.['D8']?.v).toBe('');
    expect(ws?.['B10']?.v).toBe('Source : Consolida');
    expect(ws?.['!autofilter']?.ref).toBe('B6:D8');
    const cover = wb.Sheets['export.deliverable.agenda'];
    expect(cover?.['D7']?.v).toBe('U02');
    // Contents: one linked line per view.
    expect(cover?.['D15']?.v).toBe('Compte de résultat');
    expect(cover?.['D15']?.l?.Target).toBe("#'Compte de résultat'!A1");
    expect(cover?.['E15']?.v).toBe('Le résultat dépasse le budget');
  });

  it('styles the header, freezes it with the labels and prints in landscape', async () => {
    const bytes = await writeXlsx([page], ctx, tr);
    const zip = XLSX.CFB.read(bytes, { type: 'array' });
    const file = (p: string) => new TextDecoder().decode(XLSX.CFB.find(zip, p)?.content as Uint8Array);
    const xml = file('/xl/worksheets/sheet2.xml');
    expect(xml).toContain(
      '<pane xSplit="2" ySplit="6" topLeftCell="C7" activePane="bottomRight" state="frozen"/>',
    );
    expect(xml).toContain('showGridLines="0"');
    expect(xml).toContain('orientation="landscape"');
    expect(xml).toContain('fitToWidth="1"');
    expect(xml).toContain('<tabColor rgb="FF1F3A5C"/>');
    expect(xml).toContain('&amp;LGroupe Atlas &amp;&amp; Cie&amp;C[export.deliverable.confidential]');
    // Worksheet parts in the order of the schema.
    const order = [
      '<sheetPr',
      '<dimension',
      '<sheetViews',
      '<sheetData',
      '<autoFilter',
      '<mergeCells',
      '<pageMargins',
      '<pageSetup',
      '<headerFooter',
    ];
    const at = order.map((t) => xml.indexOf(t));
    expect(at.every((v) => v >= 0)).toBe(true);
    expect([...at].sort((a, b) => a - b)).toEqual(at);
    // Every part of every sheet follows the schema sequence: Excel refuses
    // the workbook otherwise (LibreOffice does not mind).
    for (const n of [1, 2]) {
      const parts = topLevel(file(`/xl/worksheets/sheet${n}.xml`));
      const rank = parts.map((t) => SCHEMA.indexOf(t));
      expect(rank.every((r) => r >= 0)).toBe(true);
      expect([...rank].sort((a, b) => a - b)).toEqual(rank);
    }
    expect(xml.indexOf('<headerFooter')).toBeLessThan(xml.indexOf('<ignoredErrors'));
    // Header cells filled with the holding colour, in white bold Arial.
    const styles = file('/xl/styles.xml');
    const head = /<c r="B6" s="(\d+)"/.exec(xml)?.[1];
    expect(head).toBeDefined();
    expect(styles).toContain('<fgColor rgb="FF1F3A5C"/>');
    expect(styles).toContain('<name val="Georgia"/>');
    const cover = file('/xl/worksheets/sheet1.xml');
    expect(cover).not.toContain('<pane');
    expect(paneXml(0, 5, ({ r, c }) => `${c}:${r}`)).toContain('activePane="bottomLeft"');
  });
});
