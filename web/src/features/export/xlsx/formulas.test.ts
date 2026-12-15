import { describe, expect, it } from 'vitest';
import * as XLSX from 'xlsx';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { bps, money, text, type XCell, type XPage } from '../document';
import { mismatches, recompute } from '../formula-check';
import { xmlParts } from '../ooxml-check';
import { cascadeCalc, figuresCalc } from '../pages/common';
import { writeXlsx } from '../write-xlsx';
import { sheetFormulas } from './formulas';

const tr = (k: string) => (k === 'export.assumptions.sheet' ? 'Hypothèses' : k);
const ctx: ExportContext = {
  holdingName: 'Groupe',
  currency: 'MAD',
  accent: '#1F3A5C',
  logo: null,
  author: 'U01',
  generatedAt: '2026-12-15T10:00:00Z',
  maskNames: true,
  aliases: {},
};

/** Reference, compare, variance and rate in cents and basis points, as the core returns them. */
const fig = (label: string, ref: number, cmp: number): XCell[] => {
  const v = cmp - ref;
  const rate = ref === 0 ? null : Math.sign(v) * Math.round(Math.abs((v * 10_000) / Math.abs(ref)));
  return [text(label), money(ref), money(cmp), money(v), bps(rate)];
};

const pnl: XPage = {
  page: 'PNL',
  title: 'Compte de résultat',
  sheets: [
    {
      name: 'P&L',
      title: 'Résultat',
      subtitle: '',
      source: 'Source',
      header: ['Ligne', 'Budget', 'Réel', 'Écart', 'Écart %'],
      rows: [
        fig('Marge', 1_000_000_00, 1_150_000_33),
        fig('Ventes', 1_500_000_00, 1_700_000_00),
        fig('  Entité A', 900_000_00, 1_000_000_00),
        fig('  Entité B', 600_000_00, 700_000_00),
        fig('Achats', -500_000_00, -549_999_67),
        fig('Nul', 0, 12_00),
      ],
      labelCols: 1,
      calc: [...figuresCalc(1), { op: 'sum', row: 0, of: [1, 4] }, { op: 'sum', row: 1, of: [2, 3] }],
    },
    {
      name: 'Cascade',
      title: 'Cascade',
      subtitle: '',
      source: 'Source',
      header: ['Étape', 'Montant'],
      rows: [
        [text('Budget'), money(1_000_00)],
        [text('Ventes'), money(200_00)],
        [text('Achats'), money(-50_00)],
        [text('Réel'), money(1_150_00)],
      ],
      labelCols: 1,
      calc: cascadeCalc([{ kind: 'START' }, { kind: 'DELTA' }, { kind: 'DELTA' }, { kind: 'END' }]),
    },
    {
      name: 'Écart faux',
      title: 'Total qui ne somme pas',
      subtitle: '',
      source: 'Source',
      header: ['Ligne', 'Montant'],
      rows: [
        [text('A'), money(10_00)],
        [text('B'), money(20_00)],
        [text('Total'), money(31_00)],
      ],
      labelCols: 1,
      calc: [{ op: 'sum', row: 2, of: [0, 1] }],
    },
  ],
};

async function book(pages: XPage[]) {
  const bytes = await writeXlsx(pages, ctx, tr);
  return { bytes, wb: XLSX.read(bytes, { type: 'array', cellFormula: true, sheetStubs: true }) };
}

describe('Excel formulas', () => {
  it('derive variances, rates, totals and cascades, each giving back the core value', async () => {
    const { wb } = await book([pnl]);
    expect(wb.SheetNames).toEqual([
      'export.deliverable.agenda',
      'P&L',
      'Cascade',
      'Écart faux',
      'Hypothèses',
    ]);
    const s = wb.Sheets['P&L'] ?? {};
    // Body starts on row 7, column B.
    expect(s.E7?.f).toBe('ROUND(D7-C7,2)');
    expect(s.F7?.f).toBe('IF(C7=0,"",ROUND(E7/ABS(C7),4))');
    expect(s.C7?.f).toBe('ROUND(SUM(C8,C11),2)');
    expect(s.C8?.f).toBe('ROUND(SUM(C9:C10),2)');
    expect(s.C9?.f).toBe("'Hypothèses'!$E$7");
    expect(s.F12?.f).toBe('IF(C12=0,"",ROUND(E12/ABS(C12),4))');
    expect(s.F12?.t).toBe('z');
    expect(wb.Sheets.Cascade?.C10?.f).toBe('ROUND(SUM(C7:C9),2)');
    expect(mismatches(wb)).toEqual([]);
  });

  it('keep the core value where a formula would not give it back', async () => {
    const { wb } = await book([pnl]);
    const total = wb.Sheets['Écart faux']?.C9;
    expect(total?.f).toBeUndefined();
    expect(total?.v).toBe(31);
  });

  it('recompute the workbook when an amount of the « Hypothèses » sheet changes', async () => {
    const { wb } = await book([pnl]);
    const hyp = wb.Sheets['Hypothèses'] ?? {};
    expect(hyp.E7?.v).toBe(900_000);
    expect(hyp.B7?.v).toBe('P&L');
    expect(hyp.C7?.v).toBe('Ventes › Entité A');
    const after = recompute(wb, new Map([['Hypothèses!E7', 1_000_000]]));
    expect(after.get('P&L!C8')).toBe(1_600_000);
    expect(after.get('P&L!C7')).toBe(1_100_000);
    expect(after.get('P&L!E7')).toBeCloseTo(50_000.33, 6);
  });

  it('name the tables and the amounts, and colour the variances by sign', async () => {
    const { bytes, wb } = await book([pnl]);
    const names = (wb.Workbook?.Names ?? []).map((n) => `${n.Name}=${n.Ref}`);
    expect(names).toContain("Vue01_P_L='P&L'!$B$6:$F$12");
    expect(names).toContain("Hypotheses_Montants='Hypothèses'!$E$7:$E$17");
    const sheet = [...xmlParts(bytes)].find(([p]) => p.endsWith('xl/worksheets/sheet2.xml'))?.[1] ?? '';
    expect(sheet).toContain('<conditionalFormatting sqref="E7:E12 F7:F12">');
    expect(sheet.indexOf('<conditionalFormatting')).toBeLessThan(sheet.indexOf('<pageMargins'));
  });

  it('skip a rate that falls exactly between two rounded values', () => {
    const f = sheetFormulas(
      {
        name: 'x',
        title: '',
        subtitle: '',
        source: '',
        header: ['', 'a', 'b', 'v', '%'],
        rows: [[text('x'), money(20_000), money(20_001), money(1), bps(1)]],
        labelCols: 1,
        calc: figuresCalc(1),
      },
      (ri, ci) => `R${ri}C${ci}`,
    );
    expect(f.formulas.has('0:3')).toBe(true);
    expect(f.formulas.has('0:4')).toBe(false);
  });
});
