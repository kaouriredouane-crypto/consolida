import { describe, expect, it } from 'vitest';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XSheet } from '../document';
import { xmlParts } from '../ooxml-check';
import { writePptx } from '../write-pptx';
import { cascadeBounds, cascadeUnit } from './chart';
import { scaled } from './units';

/**
 * A net result of 424 M MAD with effects of a few hundred thousand
 * dirhams (real-case trial, 16/12/2026): rounding every part of the
 * stacked bars to 0.1 M put all the effects on the same level, erased
 * the small ones and squeezed the axis to 424.1–424.7.
 */
const tr = (k: string) => k;
const ctx: ExportContext = {
  holdingName: 'Groupe',
  currency: 'MAD',
  accent: '#1F3A5C',
  logo: null,
  author: 'U01',
  generatedAt: '2026-12-16T10:00:00Z',
  maskNames: true,
  aliases: {},
};
const START = 42_438_123_456;
const DELTAS = [31_234_567, -25_345_678, 1_234_567, -2_000_000, 450_000, -6_000_000, 77_000];
const END = START + DELTAS.reduce((a, b) => a + b, 0);
const amounts = [START, ...DELTAS, END];
const sheet: XSheet = {
  name: 'Cascade',
  title: 'Cascade',
  subtitle: '',
  source: '',
  header: ['Poste', 'Montant'],
  labelCols: 1,
  rows: [],
  chart: {
    kind: 'cascade',
    labels: amounts.map((_, i) => `P${i}`),
    steps: amounts.map((amount, i) => ({
      kind: i === 0 ? ('START' as const) : i === amounts.length - 1 ? ('END' as const) : ('DELTA' as const),
      amount,
    })),
  },
};

/** Values of every series of a chart part, in order. */
function seriesValues(xml: string): number[][] {
  return [...xml.matchAll(/<c:ser>[\s\S]*?<\/c:ser>/g)].map(([ser]) => {
    const val = /<c:val>([\s\S]*?)<\/c:val>/.exec(ser)?.[1] ?? '';
    return [...val.matchAll(/<c:v>([^<]*)<\/c:v>/g)].map((m) => Number(m[1]));
  });
}

describe('cascade precision', () => {
  it('keeps small effects next to large totals', () => {
    expect(scaled(42_438_123_456, 'MMAD')).toBe(424.381235);
    expect(cascadeUnit([START, END], DELTAS)).toBe('kMAD');
    expect(cascadeUnit([START, END], [250_000_000])).toBe('MMAD');
    expect(cascadeUnit([START, END], [0])).toBe('MMAD');
  });

  it('rounds the axis outwards', () => {
    expect(cascadeBounds({ min: 42_400_000_000, max: 42_480_000_000 }, 'kMAD')).toEqual({
      valAxisMinVal: 424_000,
      valAxisMaxVal: 424_800,
    });
    expect(cascadeBounds({ min: 41_234_567_800, max: 43_765_432_100 }, 'MMAD')).toEqual({
      valAxisMinVal: 410,
      valAxisMaxVal: 440,
    });
  });

  it('stacks every effect on its running level, inside the axis', async () => {
    const parts = xmlParts(await writePptx([{ page: 'SUMMARY', title: 'S', sheets: [sheet] }], ctx, tr));
    const xml = [...parts].find(([p]) => /charts\/chart\d+\.xml$/.test(p))?.[1] ?? '';
    const [base = [], total = [], up = [], down = []] = seriesValues(xml);
    let running = START;
    DELTAS.forEach((d, i) => {
      const next = running + d;
      expect(base[i + 1]).toBeCloseTo(scaled(Math.min(running, next), 'kMAD'), 4);
      expect((up[i + 1] ?? 0) + (down[i + 1] ?? 0)).toBeCloseTo(scaled(Math.abs(d), 'kMAD'), 4);
      running = next;
    });
    expect(total[0]).toBeCloseTo(scaled(START, 'kMAD'), 4);
    expect(total.at(-1)).toBeCloseTo(scaled(END, 'kMAD'), 4);
    const min = Number(xml.match(/<c:min val="([^"]+)"/)?.[1]);
    const max = Number(xml.match(/<c:max val="([^"]+)"/)?.[1]);
    const tops = base.map((b, i) => b + (total[i] ?? 0) + (up[i] ?? 0) + (down[i] ?? 0));
    for (const b of base.slice(1, -1)) expect(b).toBeGreaterThanOrEqual(min);
    for (const t of tops) expect(t).toBeLessThanOrEqual(max);
    expect(xml).toContain('formatCode="(#,##0);(#,##0);;"');
  });
});
