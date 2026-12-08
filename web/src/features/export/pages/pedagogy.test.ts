import { describe, expect, it } from 'vitest';
import type { PedAlert } from '@/backend/generated/PedAlert';
import type { ProfitRow } from '@/backend/generated/ProfitRow';
import { pedagogySteeringPage } from './pedagogy';

const tr = (k: string, v?: Record<string, string>) => (v ? `${k}:${Object.values(v).join(',')}` : k);

const row = (label: string, cohort: string | null, margin: number | null): ProfitRow => ({
  program: 'MED',
  cohort,
  label,
  headcount: 100,
  fee: margin === null ? null : 400_000,
  revenue: margin === null ? 0 : 40_000_000,
  cost: 35_000_000,
  coverage: margin === null ? 'NO_REVENUE' : 'FULL',
  margin,
  marginRatePpm: margin === null ? null : 125_000,
  costPerStudent: 350_000,
  breakEven: margin === null ? null : 80,
  safety: margin === null ? null : 20,
  breakEvenFixed: margin === null ? null : 88,
  safetyFixed: margin === null ? null : 12,
  unreachable: false,
});

const alert: PedAlert = {
  code: 'NEGATIVE_MARGIN',
  severity: 'CRITICAL',
  method: 'STATISTICAL',
  subject: 'Pharmacie',
  line: null,
  count: 1,
  value: 315,
  threshold: 328,
  amount: -4_197_700,
};

describe('teaching budget steering export', () => {
  it('gives the synthesis, the alerts and the margin by program and cohort', () => {
    const total = row('', null, 5_000_000);
    const page = pedagogySteeringPage(
      {
        profitability: {
          method: 'STATISTICAL',
          programs: [row('Médecine', null, 5_000_000)],
          cohorts: [row('Médecine N1', 'Médecine N1', 5_000_000)],
          total,
          missingFees: [],
        },
        alerts: [alert],
        headline: 'La marge atteint 50 k MAD',
        fileName: 'demo.xlsx',
        methodLabel: 'Méthode statistique',
      },
      tr,
    );
    expect(page.page).toBe('PEDAGOGY');
    expect(page.sheets.map((s) => s.rows.length)).toEqual([6, 1, 2, 1]);
    for (const s of page.sheets) for (const r of s.rows) expect(r).toHaveLength(s.header.length);
    expect(page.sheets[0]?.title).toBe('La marge atteint 50 k MAD');
    // Ratios: millionths → basis points; the margin stays in cents (C5).
    expect(page.sheets[0]?.rows[3]?.[1]).toEqual({ k: 'bps', v: 1250 });
    expect(page.sheets[2]?.rows[1]?.[5]).toEqual({ k: 'money', v: 5_000_000 });
    expect(page.sheets[2]?.bold).toEqual([1]);
    expect(page.sheets[1]?.rows[0]?.[2]).toEqual({ k: 'text', v: 'Pharmacie' });
    // Break-even with the groups recomputed, then at the current groups.
    expect(page.sheets[2]?.rows[0]?.slice(7)).toEqual([
      { k: 'int', v: 80 },
      { k: 'int', v: 20 },
      { k: 'int', v: 88 },
    ]);
  });

  it('leaves the margin empty when the fees are missing (invariant 6)', () => {
    const total = row('', null, null);
    const page = pedagogySteeringPage(
      {
        profitability: {
          method: 'NOMINATIVE',
          programs: [total],
          cohorts: [row('N1', 'N1', null)],
          total,
          missingFees: [],
        },
        alerts: [],
        headline: 'h',
        fileName: 'f',
        methodLabel: 'm',
      },
      tr,
    );
    expect(page.sheets).toHaveLength(3);
    expect(page.sheets[0]?.rows[2]?.[1]).toEqual({ k: 'empty' });
    expect(page.sheets[2]?.rows[0]?.[5]).toEqual({ k: 'empty' });
  });
});
