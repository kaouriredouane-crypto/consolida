import { describe, expect, it } from 'vitest';
import * as XLSX from 'xlsx';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { bps, money, neutralise, text, type XPage } from './document';
import { fileName, paneXml, sheetName, writeXlsx } from './write-xlsx';

const tr = (k: string) => `[${k}]`;
const ctx: ExportContext = {
  holdingName: 'Groupe Atlas',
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
  });

  it('names the file after the holding, the page and the date', () => {
    expect(fileName('Groupe Atlas', 'Compte de résultat', '2026-12-05T10:30:00Z', 'xlsx')).toBe(
      'Groupe_Atlas_Compte_de_resultat_2026-12-05.xlsx',
    );
  });

  it('writes values with formats, never formulas, under the title, subtitle and source', async () => {
    const wb = XLSX.read(await writeXlsx([page], ctx, tr), { type: 'array', cellStyles: true });
    expect(wb.SheetNames).toEqual(['export.cover.sheet', 'Compte de résultat']);
    const ws = wb.Sheets['Compte de résultat'];
    expect(ws?.['A1']?.v).toBe('Le résultat dépasse le budget');
    expect(ws?.['A3']?.v).toBe('Source : Consolida');
    expect(ws?.['A5']?.v).toBe('Poste');
    expect(ws?.['A6']?.v).toBe('\'=HYPERLINK("x")');
    expect(ws?.['A6']?.f).toBeUndefined();
    expect(ws?.['B6']?.v).toBe(123456.78);
    expect(ws?.['B6']?.z).toBe('#,##0;-#,##0;0');
    expect(ws?.['C6']?.v).toBeCloseTo(-0.031);
    expect(ws?.['C7']).toBeUndefined();
    expect(ws?.['!autofilter']?.ref).toBe('A5:C7');
    const cover = wb.Sheets['export.cover.sheet'];
    expect(cover?.['B4']?.v).toBe('U02');
  });

  it('freezes the header row and the label columns', async () => {
    const bytes = await writeXlsx([page], ctx, tr);
    const zip = XLSX.CFB.read(bytes, { type: 'array' });
    const xml = new TextDecoder().decode(
      XLSX.CFB.find(zip, '/xl/worksheets/sheet2.xml')?.content as Uint8Array,
    );
    expect(xml).toContain(
      '<pane xSplit="1" ySplit="5" topLeftCell="B6" activePane="bottomRight" state="frozen"/>',
    );
    const cover = new TextDecoder().decode(
      XLSX.CFB.find(zip, '/xl/worksheets/sheet1.xml')?.content as Uint8Array,
    );
    expect(cover).not.toContain('<pane');
    expect(paneXml(0, 5, ({ r, c }) => `${c}:${r}`)).toContain('activePane="bottomLeft"');
  });
});
