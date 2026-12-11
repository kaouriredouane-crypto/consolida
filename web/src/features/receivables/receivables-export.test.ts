import { describe, expect, it } from 'vitest';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { ReceivablesView } from '@/backend/generated/ReceivablesView';
import { receivablesPage } from './receivables-export';

const amounts = (total: number) => ({
  total,
  buckets: [total, 0, 0, 0, 0, 0, 0],
  credit: 0,
  debit: total,
  overdue: 0,
  over90: 0,
  dso: null,
});
const view = {
  version: 'R2027',
  period: '2027-03',
  entities: [{ entity: 'UA', source: 'LEDGER', amounts: amounts(100) }],
  total: amounts(100),
  customers: [
    { entity: 'UA', customer: 'C001', name: 'Famille Secret', amounts: amounts(100), shareBps: 10_000 },
  ],
  provision: {
    base: 50,
    proposed: 25,
    booked: 0,
    adjustment: 25,
    entities: [
      { entity: 'UA', name: 'Université', vatBps: 2_000, base: 50, proposed: 25, booked: 0, adjustment: 25 },
    ],
    customers: [
      {
        entity: 'UA',
        customer: 'C001',
        name: 'Famille Secret',
        debit: 60,
        over90: 60,
        base: 50,
        proposed: 25,
        rule: { kind: 'RATE', rateBps: 5_000 },
        reason: 'Litige avec M. Secret',
        canEdit: true,
      },
    ],
  },
  dunning: [
    {
      entity: 'UA',
      customer: 'C001',
      name: 'Famille Secret',
      total: 60,
      overdue: 60,
      over90: 60,
      proposed: 'NOTICE',
      last: { level: 'FIRST', date: '2027-02-20', comment: 'Appel à M. Secret' },
      behind: true,
      canEdit: true,
    },
  ],
} as unknown as ReceivablesView;
const ctx = (maskNames: boolean) => ({ maskNames }) as ExportContext;
const tr = (k: string) => k;
const texts = (masked: boolean) =>
  receivablesPage(view, tr, ctx(masked), 'MAD')
    .sheets.flatMap((s) => [...s.header, ...s.rows.flat().map((c) => ('v' in c ? String(c.v) : ''))])
    .join('|');

describe('receivables export', () => {
  it('exports codes, never names nor exception reasons', () => {
    const all = texts(false);
    expect(all).toContain('C001');
    expect(all).not.toContain('Famille');
    expect(all).not.toContain('Litige');
  });

  it('leaves the reminder comments out when names are masked', () => {
    expect(texts(false)).toContain('Appel à M. Secret');
    expect(texts(true)).not.toContain('Secret');
    const page = receivablesPage(view, tr, ctx(true), 'MAD');
    expect(page.page).toBe('RECEIVABLES');
    expect(page.sheets.map((s) => s.rows.length)).toEqual([2, 1, 2, 1, 1]);
  });
});
