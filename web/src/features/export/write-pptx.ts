import type PptxGenJS from 'pptxgenjs';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { Unit } from '@/lib/format';
import type { XPage, XSheet } from './document';
import { addChart, type Box } from './pptx/chart';
import { BORDER, FONT, INK, TEXT_2, TEXT_3, hex } from './pptx/palette';
import { patchCharts } from './pptx/patch';
import { addTable, tableChunks } from './pptx/table';
import { moneyAmounts, tableUnitFor } from './pptx/units';

type Translate = (key: string, values?: Record<string, string>) => string;

/** 16:9 slide, in inches. */
const W = 13.333;
const H = 7.5;
const M = 0.6;
const CONTENT: Box = { x: M, y: 1.75, w: W - 2 * M, h: 4.75 };

/** One slide to write: a view, or one part of a long table. */
interface SlidePlan {
  sheet: XSheet;
  rows: number[];
  part: number;
  parts: number;
}

/** Slides of the pages: a chart slide per charted view, table slides otherwise. */
export function planSlides(pages: XPage[]): SlidePlan[] {
  return pages.flatMap((p) =>
    p.sheets.flatMap((sheet) => {
      if (sheet.chart) return [{ sheet, rows: [], part: 1, parts: 1 }];
      const kept = sheet.deckRows ?? sheet.rows.map((_, i) => i);
      const chunks = tableChunks(kept.length);
      return chunks.map((idx, i) => ({
        sheet,
        rows: idx.map((j) => kept[j] ?? 0),
        part: i + 1,
        parts: chunks.length,
      }));
    }),
  );
}

/** Message title, subtitle and source of a slide (DESIGN §6.1 to §6.3). */
function frame(slide: PptxGenJS.Slide, title: string, subtitle: string, source: string, accent: string) {
  slide.addShape('rect', {
    x: M,
    y: 0.45,
    w: 0.08,
    h: 0.62,
    fill: { color: accent },
    line: { color: accent },
  });
  slide.addText(title, {
    x: M + 0.22,
    y: 0.38,
    w: W - 2 * M - 0.22,
    h: 0.78,
    fontFace: FONT,
    fontSize: 22,
    bold: true,
    color: INK,
    valign: 'middle',
    fit: 'shrink',
  });
  slide.addText(subtitle, {
    x: M,
    y: 1.2,
    w: W - 2 * M,
    h: 0.4,
    fontFace: FONT,
    fontSize: 12,
    color: TEXT_2,
  });
  slide.addText(source, { x: M, y: 6.55, w: W - 2 * M, h: 0.3, fontFace: FONT, fontSize: 9, color: TEXT_3 });
}

/** Footer of every slide but the cover: holding, logo, page number. */
function footer(slide: PptxGenJS.Slide, ctx: ExportContext, logo: string | null) {
  slide.addShape('line', { x: M, y: 6.95, w: W - 2 * M, h: 0, line: { color: BORDER, width: 0.75 } });
  const left = logo ? M + 0.42 : M;
  if (logo)
    slide.addImage({
      data: logo,
      x: M,
      y: 7.02,
      w: 0.32,
      h: 0.32,
      sizing: { type: 'contain', w: 0.32, h: 0.32 },
    });
  slide.addText(ctx.holdingName, {
    x: left,
    y: 7.02,
    w: 6,
    h: 0.32,
    fontFace: FONT,
    fontSize: 9,
    color: TEXT_3,
  });
  slide.slideNumber = {
    x: W - M - 1,
    y: 7.02,
    w: 1,
    h: 0.32,
    fontFace: FONT,
    fontSize: 9,
    color: TEXT_3,
    align: 'right',
  };
}

function cover(
  pptx: PptxGenJS,
  pages: XPage[],
  ctx: ExportContext,
  accent: string,
  logo: string | null,
  tr: Translate,
) {
  const slide = pptx.addSlide();
  slide.addShape('rect', { x: 0, y: 0, w: 0.28, h: H, fill: { color: accent }, line: { color: accent } });
  if (logo)
    slide.addImage({ data: logo, x: 1, y: 0.9, w: 1.2, h: 1.2, sizing: { type: 'contain', w: 1.2, h: 1.2 } });
  slide.addText(ctx.holdingName, {
    x: 1,
    y: 2.5,
    w: 11,
    h: 0.5,
    fontFace: FONT,
    fontSize: 16,
    color: TEXT_2,
  });
  slide.addText(pages.map((p) => p.title).join(' · '), {
    x: 1,
    y: 3.05,
    w: 11,
    h: 1.2,
    fontFace: FONT,
    fontSize: 36,
    bold: true,
    color: INK,
    valign: 'top',
    fit: 'shrink',
  });
  const lines = [
    `${tr('export.cover.author')} : ${ctx.author}`,
    `${tr('export.cover.date')} : ${ctx.generatedAt.slice(0, 10).split('-').reverse().join('/')}`,
    `${tr('export.cover.currency')} : ${ctx.currency}`,
    ...(ctx.maskNames ? [tr('export.cover.masked')] : []),
  ];
  slide.addText(lines.join('\n'), {
    x: 1,
    y: 5.2,
    w: 11,
    h: 1.2,
    fontFace: FONT,
    fontSize: 12,
    color: TEXT_2,
    valign: 'top',
  });
}

function escapeXml(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

/** PNG data of the holding logo; other formats are left out of the slides. */
function pngLogo(logo: string | null): string | null {
  return logo?.startsWith('data:image/png;base64,') ? logo.slice('data:'.length) : null;
}

/**
 * Writes the pages as a .pptx file (EX-E02): a cover, then one slide per
 * view with its message title, subtitle, native chart or table, source
 * and page number, in the holding colour.
 */
export async function writePptx(pages: XPage[], ctx: ExportContext, tr: Translate): Promise<Uint8Array> {
  const { default: Pptx } = await import('pptxgenjs');
  const pptx = new Pptx();
  pptx.layout = 'LAYOUT_WIDE';
  pptx.author = ctx.author;
  // pptxgenjs writes the company into docProps/app.xml without escaping
  // it: « Atlas & Santé » would make the file unreadable.
  pptx.company = escapeXml(ctx.holdingName);
  pptx.title = pages.map((p) => p.title).join(' · ');
  const accent = hex(ctx.accent);
  const logo = pngLogo(ctx.logo);
  const names = {
    base: tr('export.chart.base'),
    total: tr('export.chart.total'),
    up: tr('export.chart.up'),
    down: tr('export.chart.down'),
  };
  cover(pptx, pages, ctx, accent, logo, tr);
  for (const plan of planSlides(pages)) {
    const { sheet } = plan;
    const slide = pptx.addSlide();
    const title = plan.part > 1 ? `${sheet.title} ${tr('export.continued')}` : sheet.title;
    frame(slide, title, sheet.subtitle, sheet.source, accent);
    let unit: Unit;
    if (sheet.chart) {
      unit = addChart(
        pptx,
        slide,
        sheet.chart,
        { ...CONTENT, y: CONTENT.y + 0.3, h: CONTENT.h - 0.3 },
        accent,
        names,
      );
    } else {
      unit = tableUnitFor(moneyAmounts(sheet.rows));
      addTable(slide, sheet, plan.rows, { ...CONTENT, y: CONTENT.y + 0.3, h: CONTENT.h - 0.3 }, unit, accent);
    }
    slide.addText(tr('export.unitNote', { unit: tr(`units.${unit}`) }), {
      x: CONTENT.x,
      y: CONTENT.y,
      w: CONTENT.w,
      h: 0.28,
      fontFace: FONT,
      fontSize: 9,
      color: TEXT_3,
      align: 'right',
    });
    footer(slide, ctx, logo);
  }
  const out = (await pptx.write({ outputType: 'uint8array' })) as Uint8Array;
  return patchCharts(out);
}
