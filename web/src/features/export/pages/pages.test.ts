import { describe, expect, it } from 'vitest';
import type { ControlsReport } from '@/backend/generated/ControlsReport';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { PnlStatement } from '@/backend/generated/PnlStatement';
import type { SourceInfo } from '@/backend/generated/SourceInfo';
import type { Kit } from '../kit';
import { controlsPage, person } from './controls';
import { pnlPage } from './pnl';

const kit: Kit = {
  tr: (k, v) => (v ? `${k}:${Object.values(v).join(',')}` : k),
  labels: {
    entity: (c) => `E-${c}`,
    bu: (c) => `B-${c}`,
    account: (c) => `A-${c}`,
    family: (c) => `F-${c}`,
    version: (c) => c,
    kpi: (c) => `K-${c}`,
  },
  headline: () => 'Le résultat dépasse le budget',
  scope: (m) => m,
  driver: (c) => c ?? '',
  period: (p) => p,
};
const sources: SourceInfo = { versions: [], lines: 0, batchCount: 0, firstBatch: null, lastBatch: null };
const ctx = (maskNames: boolean): ExportContext => ({
  holdingName: 'Groupe Atlas',
  currency: 'MAD',
  accent: null,
  logo: null,
  author: 'U02',
  generatedAt: '2026-12-05T10:00:00Z',
  maskNames,
  aliases: maskNames ? { 'cg.groupe': 'U02' } : {},
});

describe('exported pages', () => {
  it('unfolds every level of the statement, with the N-1 and landing columns', () => {
    const fig = {
      reference: 100,
      compare: 150,
      variance: 50,
      varianceBps: 5000,
      favorable: true,
      prior: 90,
      landing: 160,
    };
    const r = {
      currency: 'MAD',
      reference: 'B2027',
      compare: 'R2027',
      prior: 'A2026',
      priorFrom: null,
      priorTo: null,
      hasLanding: true,
      rows: [
        {
          id: 'F:REVENUE',
          parentId: null,
          kind: 'FAMILY',
          level: 0,
          code: 'REVENUE',
          hasChildren: true,
          family: 'REVENUE',
          account: null,
          entity: null,
          bu: null,
          members: [],
          figures: fig,
        },
        {
          id: 'A:7111',
          parentId: 'F:REVENUE',
          kind: 'ACCOUNT',
          level: 1,
          code: '7111',
          hasChildren: false,
          family: 'REVENUE',
          account: '7111',
          entity: null,
          bu: null,
          members: [],
          figures: fig,
        },
      ],
      coverage: null,
      warnings: [],
      toClassify: { lines: 0, cents: 0 },
      sources,
      headline: { key: 'x', params: [] },
    } as unknown as PnlStatement;
    const page = pnlPage(r, kit, 'pnl|HOLDING', 'Source : Consolida');
    const sheet = page.sheets[0];
    expect(sheet?.title).toBe('Le résultat dépasse le budget');
    expect(sheet?.header).toEqual([
      'export.line',
      'B2027',
      'R2027',
      'common.variance',
      'common.variancePct',
      'pnl.priorColumn:A2026',
      'common.landing',
    ]);
    expect(sheet?.rows[0]?.[0]).toEqual({ k: 'text', v: 'families.REVENUE' });
    expect(sheet?.rows[1]?.[0]).toEqual({ k: 'text', v: '  A-7111' });
    expect(sheet?.rows[1]?.slice(1)).toEqual([
      { k: 'money', v: 100 },
      { k: 'money', v: 150 },
      { k: 'money', v: 50 },
      { k: 'bps', v: 5000 },
      { k: 'money', v: 90 },
      { k: 'money', v: 160 },
    ]);
  });

  it('replaces the login of an importer by its code when names are masked', () => {
    expect(person(ctx(true), 'cg.groupe')).toBe('U02');
    expect(person(ctx(true), 'inconnu')).toBe('—');
    expect(person(ctx(false), 'cg.groupe')).toBe('cg.groupe');
    const r = {
      checks: [{ code: 'RECIPROCITY', status: 'OK', count: 0 }],
      headline: { key: 'x', params: [] },
      data: {
        currency: 'MAD',
        reciprocity: [],
        reciprocityStatus: 'OK',
        coverage: null,
        coverageStatus: 'OK',
        toClassify: { lines: 0, cents: 0 },
        toClassifyStatus: 'OK',
      },
      imports: [
        {
          batch: 12,
          fileName: 'ua.xlsx',
          createdAt: '2026-12-01T09:00:00Z',
          createdBy: 'cg.groupe',
          reason: 'EMPTY',
          count: 3,
        },
      ],
      versions: [],
      missingComments: [],
      audit: null,
    } as unknown as ControlsReport;
    const page = controlsPage(r, kit, 'controls', 'Source', ctx(true));
    const imports = page.sheets.find((s) => s.name === 'export.sheets.imports');
    expect(imports?.rows[0]?.[3]).toEqual({ k: 'text', v: 'U02' });
    expect(JSON.stringify(page)).not.toContain('cg.groupe');
  });
});
