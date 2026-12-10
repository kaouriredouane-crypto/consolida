import { describe, expect, it } from 'vitest';
import type { IfrsStatementsView } from '@/backend/generated/IfrsStatementsView';
import type { XCell } from '@/features/export/document';
import { ifrsStatementsPage } from './ifrs-statements-export';
import { stepCitation } from './format';

const line = (
  key: string,
  level: string,
  cents: number,
  previous: number | null = null,
  optional = false,
) => ({
  key,
  level,
  optional,
  cents,
  previous,
});
const view = {
  version: 'R2027',
  period: '2027-12',
  simulate: true,
  compareSheetPeriod: '2026-12',
  compareIncomePeriod: '2026-12',
  assets: [
    line('nonCurrentAssets', 'SECTION', 0),
    line('rightOfUse', 'LINE', 900, 0),
    line('negativeGoodwill', 'LINE', 0, 0, true),
    line('totalAssets', 'TOTAL', 900, 0),
  ],
  equityLiabilities: [line('totalEquityLiabilities', 'TOTAL', 900, 0)],
  income: [line('netResult', 'TOTAL', -40, 10)],
  comprehensive: [line('totalComprehensive', 'TOTAL', -40, 10)],
  bridge: {
    cgncEquity: 1_000,
    cgncResult: 100,
    cgncMinority: 50,
    rows: [
      {
        step: 'IFRS16',
        paragraphs: ['IFRS 16 §26', 'IFRS 16 §C8(b)(ii)'],
        opening: -20,
        result: -10,
        oci: 0,
        closing: -30,
        minority: -3,
      },
    ],
    ifrsEquity: 970,
    ifrsResult: 90,
    ifrsOci: 0,
    ifrsMinority: 47,
  },
} as unknown as IfrsStatementsView;
const tr = (k: string) => k;

const page = ifrsStatementsPage(view, tr, 'MAD');
/** Value of a cell, whatever its kind. */
const val = (c: XCell | undefined) => (c && 'v' in c ? c.v : undefined);
const sheet = (i: number) => page.sheets[i] ?? { rows: [], bold: [], subtitle: '' };

describe('ifrsStatementsPage', () => {
  it('exports position, income and bridge', () => {
    expect(page.page).toBe('IFRS_STATEMENTS');
    expect(page.sheets.map((s) => s.name)).toEqual([
      'ifrsStatements.export.position',
      'ifrsStatements.export.income',
      'ifrsStatements.export.bridge',
    ]);
  });

  it('hides empty optional lines and bolds sections and totals', () => {
    const labels = sheet(0).rows.map((r) => val(r[0]));
    expect(labels).not.toContain('ifrsStatements.rows.negativeGoodwill');
    expect(labels).toContain('ifrsStatements.rows.rightOfUse');
    expect(sheet(0).bold).toEqual([0, 2, 3]);
  });

  it('marks the simulation in the scope', () => {
    expect(sheet(0).subtitle).toContain('ifrsStatements.mode.simulation');
  });

  it('frames each step between CGNC and IFRS with its citation', () => {
    const rows = sheet(2).rows;
    expect(rows).toHaveLength(3);
    expect(val(rows[0]?.[0])).toBe('ifrsStatements.bridge.cgnc');
    expect(val(rows[1]?.[0])).toBe('IFRS 16 — ifrsStatements.steps.IFRS16');
    expect(val(rows[1]?.[1])).toBe('IFRS 16 §26, §C8(b)(ii)');
    expect(val(rows[2]?.[0])).toBe('ifrsStatements.bridge.ifrs');
  });

  it('names the standard once per run of paragraphs', () => {
    expect(stepCitation(['IFRS 3 §B63', 'IAS 36 §10', 'IFRS 1 C4(g)'])).toBe(
      'IFRS 3 §B63, IAS 36 §10, IFRS 1 C4(g)',
    );
  });
});
