import { describe, expect, it } from 'vitest';
import type { IfrsView } from '@/backend/generated/IfrsView';
import { ifrsPage } from './ifrs-export';

const proposal = (entity: string, standard: 'IFRS16' | 'IAS19' | 'IAS12', cents: number) => ({
  entity,
  standard,
  basis: standard === 'IFRS16' ? 'REGISTER' : standard === 'IAS19' ? 'CENSUS' : 'RESTATEMENTS',
  paragraphs: [
    `${standard.replace(/^(IFRS|IAS)/, '$1 ')} §22`,
    `${standard.replace(/^(IFRS|IAS)/, '$1 ')} §26`,
  ],
  lines: [
    { code: '2380', cents },
    { code: '1488', cents: -cents },
  ],
  equityOpening: -100,
  result: -200,
  oci: 0,
  details: [],
  fingerprint: 'x',
});
const view = {
  version: 'R2027',
  period: '2027-03',
  periods: ['2027-03'],
  currency: 'MAD',
  openingVersion: 'R2026',
  openingPeriod: '2026-08',
  items: [
    {
      proposal: proposal('UB', 'IAS12', 50),
      status: 'PROPOSED',
      changed: false,
      reason: null,
      decidedBy: null,
      decidedAt: null,
    },
    {
      proposal: proposal('UA', 'IFRS16', 1_000),
      status: 'REJECTED',
      changed: false,
      reason: 'Non significatif',
      decidedBy: 'cg.groupe',
      decidedAt: '2027-04-02T10:00:00Z',
    },
  ],
  totals: {
    proposed: 1,
    validated: 0,
    rejected: 1,
    validatedEquity: 0,
    validatedResult: 0,
    validatedOci: 0,
    pendingResult: 0,
  },
  leases: [],
  employees: [{ entity: 'UA', code: 'S-1', birth: '1980-01-02', hire: '2010-01-01', salaryCents: 1_234_500 }],
  staff: [{ entity: 'UA', count: 4 }],
  settings: {},
  entities: [],
  leaseEntities: [],
  canDecide: true,
  canEditStaff: true,
  canEditSettings: true,
  locked: false,
  warnings: [],
} as unknown as IfrsView;

describe('IFRS export', () => {
  const page = ifrsPage(view, (k) => k, 'MAD');
  it('lists the proposals by standard with their citation and decision', () => {
    const sheet = page.sheets[0];
    expect(sheet?.rows[0]?.[1]).toEqual({ k: 'text', v: 'IFRS 16' });
    expect(sheet?.rows[0]?.[2]).toEqual({ k: 'text', v: 'IFRS 16 §22, §26' });
    expect(sheet?.rows[0]?.[9]).toEqual({ k: 'text', v: 'Non significatif' });
    expect(sheet?.rows[1]?.[1]).toEqual({ k: 'text', v: 'IAS 12' });
  });
  it('writes the entries as debit and credit', () => {
    const lines = page.sheets[1]?.rows ?? [];
    expect(lines).toHaveLength(4);
    expect(lines[0]?.[4]).toEqual({ k: 'money', v: 1_000 });
    expect(lines[1]?.[5]).toEqual({ k: 'money', v: 1_000 });
  });
  it('never exports a salary or a date of birth', () => {
    const all = JSON.stringify(page);
    expect(all).not.toContain('1234500');
    expect(all).not.toContain('1980-01-02');
    expect(page.sheets[3]?.rows).toEqual([
      [
        { k: 'text', v: 'UA' },
        { k: 'text', v: '4' },
      ],
    ]);
  });
});
