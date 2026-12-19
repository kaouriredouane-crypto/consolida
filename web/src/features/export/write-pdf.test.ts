import { readFileSync } from 'node:fs';
import fontkit from '@pdf-lib/fontkit';
import { PDFDocument } from 'pdf-lib';
import { describe, expect, it } from 'vitest';
import type { Comment } from '@/backend/generated/Comment';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { money, text, type XPage } from './document';
import { niceStep } from './pdf/chart';
import { drawable } from './pdf/painter';
import { woffToSfnt } from './pdf/woff';
import { inScope } from './pages/notes';
import { writePdf } from './write-pdf';

const font = (w: number) => readFileSync(`node_modules/@fontsource/inter/files/inter-latin-${w}-normal.woff`);
const files = {
  regular: font(400),
  bold: font(600),
  title: readFileSync('node_modules/@fontsource/source-serif-4/files/source-serif-4-latin-600-normal.woff'),
};
const tr = (k: string, v?: Record<string, string>) => `[${k}${v ? `:${Object.values(v).join(',')}` : ''}]`;
const ctx: ExportContext = {
  holdingName: 'Groupe Atlas & Santé',
  currency: 'MAD',
  accent: '#0f766e',
  logo: null,
  author: 'U02',
  generatedAt: '2026-12-05T10:30:00Z',
  maskNames: true,
  aliases: {},
};
const steps = [
  { kind: 'START' as const, amount: 100_000_000_00 },
  { kind: 'DELTA' as const, amount: 5_000_000_00 },
  { kind: 'DELTA' as const, amount: -2_000_000_00 },
  { kind: 'END' as const, amount: 103_000_000_00 },
];
const sheet = {
  name: 'Détail',
  title: 'Détail',
  subtitle: 'Montants, MAD',
  source: 'Source : Consolida',
  header: ['Poste', 'Budget'],
  rows: Array.from({ length: 60 }, (_, i) => [text(`Poste ${i}`), money(i * 1_000_000_00)]),
  labelCols: 1,
};
const page: XPage = {
  page: 'BRIDGE',
  title: 'Cascade des écarts',
  sheets: [
    {
      ...sheet,
      name: 'Par poste',
      title: 'Le résultat dépasse le budget',
      chart: { kind: 'cascade', labels: ['Budget', 'Ventes', 'Achats', 'Réalisé'], steps },
    },
    {
      ...sheet,
      name: 'Tendance',
      title: 'Tendance',
      chart: {
        kind: 'line',
        categories: ['janv.', 'févr.', 'mars'],
        series: [{ name: 'R', values: [1e9, null, 3e9] }],
      },
    },
    sheet,
  ],
};
const comment = (over: Partial<Comment>): Comment => ({
  id: 1,
  version: 'R2027',
  entity: 'E1',
  bu: null,
  account: '7111',
  period: '2026-10',
  parent: null,
  author: 'ctrl',
  authorName: 'Contrôleur',
  createdAt: '2026-11-01',
  body: 'Hausse des effectifs',
  keyMessage: false,
  status: 'OPEN',
  ...over,
});

describe('pdf export', () => {
  it('turns WOFF fonts into sfnt data', () => {
    const sfnt = woffToSfnt(files.regular);
    expect(new DataView(sfnt.buffer).getUint32(0)).toBe(0x00010000);
    expect(() => woffToSfnt(new Uint8Array(64))).toThrow();
  });

  it('replaces the characters the embedded font does not have', async () => {
    const doc = await PDFDocument.create();
    doc.registerFontkit(fontkit);
    const font = await doc.embedFont(woffToSfnt(files.regular), { subset: false });
    expect(drawable('12\u202f345 · N\u20111 · B2027 \u2192 R2027 \u{1F600}', font)).toBe(
      '12\u2009345 · N-1 · B2027 \u203a R2027 ',
    );
    expect(() => font.encodeText(drawable('+0,7\u202f%', font))).not.toThrow();
  });

  it('chooses round axis steps', () => {
    expect(niceStep(100)).toBe(50);
    expect(niceStep(7)).toBe(2);
    expect(niceStep(0)).toBe(1);
  });

  it('keeps the comments of the version, months and perimeter exported', () => {
    const scope = {
      version: 'R2027',
      from: '2026-09',
      to: '2027-03',
      perimeter: { kind: 'ENTITIES' as const, codes: ['E1'] },
    };
    expect(inScope(comment({}), scope)).toBe(true);
    expect(inScope(comment({ period: null }), scope)).toBe(true);
    expect(inScope(comment({ version: 'B2027' }), scope)).toBe(false);
    expect(inScope(comment({ period: '2027-05' }), scope)).toBe(false);
    expect(inScope(comment({ entity: 'E2' }), scope)).toBe(false);
    expect(inScope(comment({ entity: 'E2' }), { ...scope, perimeter: { kind: 'HOLDING' } })).toBe(true);
  });

  it('writes cover, contents, a page per chart, the table over several pages and the comments', async () => {
    const notes = {
      ...sheet,
      name: 'Notes',
      title: 'Commentaires',
      header: ['Poste', 'Texte'],
      rows: [[text('7111'), text('Hausse '.repeat(40))]],
      labelCols: 2,
    };
    const bytes = await writePdf([page], ctx, tr, files, {
      cover: { scope: 'Holding', period: 'sept. 26 – mars 27', versions: 'B2027 → R2027' },
      notes,
    });
    expect(new TextDecoder().decode(bytes.slice(0, 5))).toBe('%PDF-');
    const doc = await PDFDocument.load(bytes);
    // Cover + contents + 2 chart pages + a 60-row table on 3 pages + 1 page of comments.
    expect(doc.getPageCount()).toBe(8);
    const [w, h] = [doc.getPage(0).getWidth(), doc.getPage(0).getHeight()];
    expect(w).toBeGreaterThan(h);
    expect(doc.getTitle()).toBe('Groupe Atlas & Santé — Cascade des écarts');
    expect(doc.getAuthor()).toBe('U02');
  });
});
