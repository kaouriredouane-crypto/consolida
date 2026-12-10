import { describe, expect, it } from 'vitest';
import type { AssetsView } from '@/backend/generated/AssetsView';
import type { BalanceView } from '@/backend/generated/BalanceView';
import type { CgncDashboardView } from '@/backend/generated/CgncDashboardView';
import type { StatementsView } from '@/backend/generated/StatementsView';
import type { TreasuryPlanView } from '@/backend/generated/TreasuryPlanView';
import type { TreasuryView } from '@/backend/generated/TreasuryView';
import { assetsPage } from '@/features/assets/assets-export';
import { balancePage } from '@/features/balance/balance-export';
import { cgncDashboardPage } from '@/features/cgnc-dashboard/cgnc-dashboard-export';
import { statementsPage } from '@/features/statements/statements-export';
import { treasuryPlanPage } from '@/features/treasury-plan/plan-export';
import { treasuryPage } from '@/features/treasury/treasury-export';

const tr = (k: string) => k;
const base = { version: 'R2027', period: '2027-03', periods: ['2027-03'], currency: 'MAD', warnings: [] };

describe('exports of the steering pages (v2.0)', () => {
  it('writes the CGNC statements with gross, depreciation, N and N-1', () => {
    const line = (key: string, level: string, net: number) => ({
      key,
      level,
      optional: false,
      gross: net + 10,
      depreciation: 10,
      net,
      previous: 5,
    });
    const v = {
      ...base,
      compare: 'R2026',
      assets: [line('fixed', 'SECTION', 0), line('tangible', 'LINE', 100), line('totalI', 'TOTAL', 100)],
      liabilities: [line('capital', 'LINE', 100)],
      income: [line('sales', 'LINE', 70)],
    } as unknown as StatementsView;
    const page = statementsPage(v, tr, 'MAD');
    expect(page.page).toBe('STATEMENTS');
    expect(page.sheets).toHaveLength(3);
    expect(page.sheets[0]?.rows[1]).toEqual([
      { k: 'text', v: 'statements.rows.tangible' },
      { k: 'money', v: 110 },
      { k: 'money', v: 10 },
      { k: 'money', v: 100 },
      { k: 'money', v: 5 },
    ]);
    expect(page.sheets[0]?.bold).toEqual([0, 2]);
  });

  it('writes one column per entity, the eliminations and the group total', () => {
    const row = (kind: string, code: string, e: [number, number], elim: number) => ({
      kind,
      code,
      labelFr: 'Libellé',
      labelEn: 'Label',
      entities: e,
      aggregate: e[0] + e[1],
      eliminations: elim,
      consolidated: e[0] + e[1] + elim,
    });
    const v = {
      ...base,
      depth: 4,
      entities: [{ code: 'UA' }, { code: 'UB' }],
      rows: [row('ACCOUNT', '7111', [-100, -50], 20), row('RECIPROCITY_GAP', '', [0, 0], 0)],
      classes: [],
      total: row('ACCOUNT', '', [0, 0], 0),
      pairs: [
        {
          side: 'INCOME',
          first: 'UA',
          second: 'UB',
          firstCents: 20,
          secondCents: 18,
          eliminated: 18,
          gap: 2,
        },
      ],
    } as unknown as BalanceView;
    const page = balancePage(v, tr, 'MAD', false);
    expect(page.sheets[0]?.header).toEqual([
      'balance.table.account',
      'UA',
      'UB',
      'balance.table.aggregate',
      'balance.table.eliminations',
      'balance.table.consolidated',
    ]);
    expect(page.sheets[0]?.rows[0]?.[0]).toEqual({ k: 'text', v: '7111 Libellé' });
    expect(page.sheets[0]?.rows[0]?.[5]).toEqual({ k: 'money', v: -130 });
    expect(page.sheets[0]?.bold).toEqual([1, 2]);
    expect(page.sheets[1]?.rows[0]?.[5]).toEqual({ k: 'money', v: 2 });
  });

  it('keeps the unit of each indicator and the contribution total', () => {
    const v = {
      ...base,
      compare: 'R2026',
      indicators: [
        { key: 'revenue', kind: 'AMOUNT', value: 100, previous: 90 },
        { key: 'ebitdaRate', kind: 'PERCENT', value: 3_170, previous: null },
        { key: 'liquidity', kind: 'TIMES', value: 5_700, previous: 900 },
      ],
      cascade: [
        { code: 'revenue', kind: 'START', amount: 100 },
        { code: 'netResult', kind: 'END', amount: 40 },
      ],
      tfr: [],
      caf: [],
      assets: [],
      liabilities: [],
      contributions: [
        { entity: 'UA', name: 'Université', revenue: 100, valueAdded: 80, ebitda: 60, netResult: 40 },
      ],
      contributionTotal: { entity: '', name: '', revenue: 100, valueAdded: 80, ebitda: 60, netResult: 40 },
    } as unknown as CgncDashboardView;
    const page = cgncDashboardPage(v, tr, 'MAD');
    const rows = page.sheets[0]?.rows ?? [];
    expect(rows[0]?.[1]).toEqual({ k: 'money', v: 100 });
    expect(rows[1]?.[1]).toEqual({ k: 'bps', v: 3_170 });
    expect(rows[1]?.[2]).toEqual({ k: 'empty' });
    expect(rows[2]?.[1]).toEqual({ k: 'text', v: '0,57 ×' });
    expect(page.sheets[1]?.chart?.kind).toBe('cascade');
    const contribution = page.sheets[6];
    expect(contribution?.rows[1]?.[0]).toEqual({ k: 'text', v: 'cgncDashboard.contribution.total' });
    expect(contribution?.bold).toEqual([1]);
  });

  it('writes the delays in days and the net cash', () => {
    const v = {
      ...base,
      startPeriod: '2026-09',
      days: 212,
      indicators: [
        { key: 'dso', unit: 'DAYS', value: 624, previous: 600 },
        { key: 'netCash', unit: 'AMOUNT', value: -500, previous: null },
      ],
      amounts: [{ key: 'receivables', value: 2_000 }],
      series: [{ period: '2027-03', dso: 624, dpo: null, dio: null, netCash: -500 }],
      entities: [],
      canEdit: true,
    } as unknown as TreasuryView;
    const page = treasuryPage(v, tr, 'MAD');
    expect(page.sheets[0]?.rows[0]?.[1]).toEqual({ k: 'qty', v: 6_240 });
    expect(page.sheets[0]?.rows[1]?.[1]).toEqual({ k: 'money', v: -500 });
    expect(page.sheets[2]?.rows[0]?.[2]).toEqual({ k: 'empty' });
  });

  it('writes the cash plan by period with the opening and closing cash', () => {
    const v = {
      ...base,
      horizon: 'MONTHS12',
      entity: null,
      sources: [],
      sourcesUsed: ['A2027'],
      columns: [
        { key: '2027-04', start: null, end: null },
        { key: '2027-05', start: null, end: null },
      ],
      months: [],
      openingCash: 1_000,
      lines: [
        { key: 'customers', values: [100, 200], total: 300, manual: false },
        { key: 'netFlow', values: [100, 200], total: 300, manual: false },
        { key: 'closingCash', values: [1_100, 1_300], total: 0, manual: false },
      ],
      lowestCash: 1_100,
      lowestColumn: '2027-04',
      negativeColumns: 0,
      entities: [],
      flows: [],
    } as unknown as TreasuryPlanView;
    const page = treasuryPlanPage(v, tr, 'MAD');
    const sheet = page.sheets[0];
    expect(sheet?.header).toEqual([
      'treasuryPlan.table.heading',
      '2027-04',
      '2027-05',
      'treasuryPlan.table.total',
    ]);
    expect(sheet?.rows[0]?.[1]).toEqual({ k: 'money', v: 1_000 });
    expect(sheet?.rows[3]?.[3]).toEqual({ k: 'money', v: 1_300 });
    expect(sheet?.bold).toEqual([0, 2, 3]);
    expect(sheet?.rows.every((r) => r.length === 4)).toBe(true);
  });

  it('writes the tableau des immobilisations and the register', () => {
    const rubric = {
      rubric: '232',
      labelFr: 'Constructions',
      labelEn: 'Buildings',
      grossOpening: 100,
      acquisitions: 10,
      disposals: 0,
      grossClosing: 110,
      depOpening: 20,
      dotations: 5,
      reversals: 0,
      depClosing: 25,
      net: 85,
    };
    const v = {
      ...base,
      entity: null,
      closing: '2027-03-31',
      fiscalYear: 2027,
      rubrics: [rubric],
      total: rubric,
      dotations: [],
      assets: [
        {
          asset: {
            entity: 'UA',
            code: 'B1',
            label: 'Bâtiment',
            account: '2321',
            inService: '2020-01-01',
            cost: 110,
            lifeMonths: 240,
            method: 'LINEAR',
            disposalDate: null,
            disposalPrice: null,
          },
          depOpening: 20,
          dotation: 5,
          depClosing: 25,
          net: 85,
        },
      ],
      entities: [],
    } as unknown as AssetsView;
    const page = assetsPage(v, tr, 'MAD', true);
    expect(page.sheets[0]?.rows[0]?.[0]).toEqual({ k: 'text', v: '232 Buildings' });
    expect(page.sheets[0]?.rows[0]?.[9]).toEqual({ k: 'money', v: 85 });
    expect(page.sheets[0]?.bold).toEqual([1]);
    expect(page.sheets[1]?.rows[0]?.[3]).toEqual({ k: 'text', v: 'assets.methods.LINEAR' });
  });
});
