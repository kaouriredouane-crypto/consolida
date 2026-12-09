import { describe, expect, it } from 'vitest';
import type { StatutoryView } from '@/backend/generated/StatutoryView';
import { statutoryPage } from './statutory-export';

const line = (key: string, level: string, net: number, optional = false) => ({
  key,
  level,
  net,
  gross: net,
  depreciation: 0,
  previous: null,
  optional,
});
const view = {
  version: 'R2027',
  period: '2027-12',
  perimeter: [
    {
      entity: 'HO',
      method: 'PARENT',
      interestBps: 10_000,
      controlBps: 10_000,
      factorBps: 10_000,
      holders: [],
    },
    {
      entity: 'UB',
      method: 'FULL',
      interestBps: 8_500,
      controlBps: 8_500,
      factorBps: 10_000,
      holders: ['HO'],
    },
  ],
  assets: [
    line('fixedAssets', 'SECTION', 0),
    line('goodwill', 'LINE', 500),
    line('negativeGoodwill', 'LINE', 0, true),
  ],
  liabilities: [line('minority', 'LINE', 120)],
  income: [line('groupResult', 'TOTAL', 80)],
  journal: [
    { subsidiary: 'UB', holder: 'HO', step: 'SHARES', kind: 'ACCOUNT', code: '2510', cents: -1_000 },
    { subsidiary: 'UB', holder: 'HO', step: 'SHARES', kind: 'GOODWILL', code: '', cents: 500 },
  ],
  links: [
    {
      holder: 'HO',
      subsidiary: 'UB',
      interestBps: 8_500,
      controlBps: 8_500,
      joint: false,
      acquired: '2021-09-01',
      costCents: 1_000,
      equityCents: 600,
      goodwillYears: 10,
    },
  ],
} as unknown as StatutoryView;
const tr = (k: string, p?: Record<string, string>) => (p?.code ? `${k}:${p.code}` : k);

const page = statutoryPage(view, tr, 'MAD');
const sheet = (i: number) => page.sheets[i] ?? { rows: [], bold: [] };
const cell = (i: number, r: number, c: number) => sheet(i).rows[r]?.[c];

describe('statutoryPage', () => {
  it('exports perimeter, statements, journal and register', () => {
    expect(page.page).toBe('STATUTORY');
    expect(page.sheets.map((s) => s.name)).toEqual([
      'statutory.export.perimeter',
      'statutory.export.assets',
      'statutory.export.liabilities',
      'statutory.export.income',
      'statutory.export.journal',
      'statutory.export.register',
    ]);
  });
  it('hides empty optional rows and bolds non-line rows', () => {
    const assets = sheet(1);
    expect(assets.rows).toHaveLength(2);
    expect(assets.bold).toEqual([0]);
  });
  it('splits the journal into debit and credit columns', () => {
    expect(cell(4, 0, 3)).toMatchObject({ v: 'statutory.journal.account:2510' });
    expect(cell(4, 0, 5)).toMatchObject({ v: 1_000 });
    expect(cell(4, 1, 4)).toMatchObject({ v: 500 });
  });
  it('lists the register with method labels and percentages', () => {
    expect(cell(0, 1, 1)).toMatchObject({ v: 'statutory.methods.FULL' });
    expect(cell(5, 0, 2)).toMatchObject({ v: 8_500 });
  });
});
