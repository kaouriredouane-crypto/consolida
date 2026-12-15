import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XPage, XSheet } from '../document';
import { xmlParts } from '../ooxml-check';
import { writePdf } from '../write-pdf';
import { writePptx } from '../write-pptx';
import { cascadeBounds, drawable } from './chart';

/**
 * Degenerate charts from real data (an empty or flat cascade, a series with
 * no point) once wrote axis bounds PowerPoint refuses (NaN, max ≤ min) and
 * made it offer to repair the file.
 */
const tr = (k: string) => k;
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
type Step = { kind: 'START' | 'DELTA' | 'END'; amount: number; code: string };
const cascade = (name: string, amounts: number[]): XSheet => ({
  name,
  title: name,
  subtitle: '',
  source: '',
  header: ['Poste', 'Montant'],
  labelCols: 1,
  rows: [],
  chart: {
    kind: 'cascade',
    labels: amounts.map((_, i) => `P${i}`),
    steps: amounts.map((amount, i): Step => ({
      kind: i === 0 ? 'START' : i === amounts.length - 1 ? 'END' : 'DELTA',
      amount,
      code: String(i),
    })),
  } as NonNullable<XSheet['chart']>,
});
const pages: XPage[] = [
  {
    page: 'SUMMARY',
    title: 'Synthèse',
    sheets: [
      cascade('empty', []),
      cascade('zero', [0, 0, 0]),
      cascade('flat', [4_671_000_000, 1_000, 4_671_001_000]),
      cascade('small', [3_000_000, 200_000, 3_200_000]),
      cascade('negative', [-500_000_000, -20_000_000, -520_000_000]),
      { ...cascade('bars', []), chart: { kind: 'bar', categories: [], series: [] } } as XSheet,
    ],
  },
];

describe('degenerate charts', () => {
  it('only non-empty charts are drawn', () => {
    expect(pages[0]?.sheets.map((s) => drawable(s.chart))).toEqual([false, true, true, true, true, false]);
  });

  it('axis bounds are finite and increasing, or left to PowerPoint', () => {
    expect(cascadeBounds({ min: undefined, max: Number.NaN }, 'MMAD')).toEqual({});
    expect(cascadeBounds({ min: 0, max: 0 }, 'MMAD')).toEqual({});
    expect(cascadeBounds({ min: 46_700_000_00, max: 46_700_001_00 }, 'MMAD')).toEqual({});
  });

  it('PowerPoint charts carry no NaN and no inverted axis', async () => {
    const parts = xmlParts(await writePptx(pages, ctx, tr));
    const charts = [...parts].filter(([p]) => /charts\/chart\d+\.xml$/.test(p));
    expect(charts.length).toBe(4);
    for (const [path, xml] of charts) {
      expect(xml, path).not.toMatch(/NaN|Infinity/);
      const max = xml.match(/<c:max val="([^"]+)"/)?.[1];
      const min = xml.match(/<c:min val="([^"]+)"/)?.[1];
      if (max !== undefined && min !== undefined) expect(Number(max), path).toBeGreaterThan(Number(min));
    }
  });

  it('PDF is written with the same charts', async () => {
    const font = (w: number) =>
      readFileSync(`node_modules/@fontsource/inter/files/inter-latin-${w}-normal.woff`);
    const bytes = await writePdf(pages, ctx, tr, {
      regular: font(400),
      bold: font(600),
      title: readFileSync(
        'node_modules/@fontsource/source-serif-4/files/source-serif-4-latin-600-normal.woff',
      ),
    });
    expect(new TextDecoder().decode(bytes)).not.toMatch(/NaN|Infinity/);
  }, 30_000);
});
