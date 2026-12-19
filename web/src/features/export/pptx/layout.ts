import type PptxGenJS from 'pptxgenjs';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { BORDER, FONT, INK, KICKER, PAPER, TEXT_2, TEXT_3, TITLE_FONT } from './palette';

type Translate = (key: string, values?: Record<string, string>) => string;

/** 16:9 slide, in inches. */
export const W = 13.333;
export const H = 7.5;
export const M = 0.6;

/**
 * Font size that keeps a title within its box: PowerPoint shrinks text to
 * fit only once it is edited, so the size is chosen from the length.
 */
export function titleSize(text: string, sizes: [number, number, number]): number {
  if (text.length <= 70) return sizes[0];
  if (text.length <= 115) return sizes[1];
  return sizes[2];
}

/** A new slide on the paper of the application. */
export function paperSlide(pptx: PptxGenJS): PptxGenJS.Slide {
  const slide = pptx.addSlide();
  slide.background = { color: PAPER };
  return slide;
}

const day = (iso: string) => iso.slice(0, 10).split('-').reverse().join('/');

/**
 * Heading of a content slide, as the application heads a view (DESIGN §6.1
 * to §6.3): kicker in small letter-spaced capitals (lie-de-vin), figure
 * number, message title in the serif over an ink rule, subtitle and unit,
 * source at the foot of the content.
 */
export function heading(
  slide: PptxGenJS.Slide,
  o: { tracker: string; title: string; subtitle: string; unit: string; source: string; fig?: string },
) {
  const kicker = { fontFace: FONT, fontSize: 9, bold: true, charSpacing: 1.5, valign: 'middle' as const };
  slide.addText(o.tracker.toUpperCase(), {
    ...kicker,
    x: M,
    y: 0.24,
    w: W - 2 * M - 1.2,
    h: 0.28,
    color: KICKER,
  });
  if (o.fig)
    slide.addText(o.fig.toUpperCase(), {
      ...kicker,
      x: W - M - 1.2,
      y: 0.24,
      w: 1.2,
      h: 0.28,
      color: TEXT_3,
      align: 'right',
    });
  slide.addText(o.title, {
    x: M,
    y: 0.58,
    w: W - 2 * M,
    h: 0.98,
    fontFace: TITLE_FONT,
    fontSize: titleSize(o.title, [24, 20, 17]),
    color: INK,
    valign: 'top',
    fit: 'shrink',
    paraSpaceAfter: 0,
  });
  slide.addShape('line', { x: M, y: 1.62, w: W - 2 * M, h: 0, line: { color: INK, width: 1.25 } });
  slide.addText(o.subtitle, {
    x: M,
    y: 1.7,
    w: W - 2 * M - 2.4,
    h: 0.34,
    fontFace: FONT,
    fontSize: 11,
    color: TEXT_2,
    valign: 'top',
  });
  if (o.unit)
    slide.addText(o.unit, {
      x: W - M - 2.4,
      y: 1.7,
      w: 2.4,
      h: 0.34,
      fontFace: FONT,
      fontSize: 9,
      italic: true,
      color: TEXT_3,
      align: 'right',
      valign: 'top',
    });
  slide.addText(o.source, { x: M, y: 6.5, w: W - 2 * M, h: 0.3, fontFace: FONT, fontSize: 8, color: TEXT_3 });
}

/** Footer of every slide but the cover: logo, holding, mention, page number. */
export function footer(slide: PptxGenJS.Slide, ctx: ExportContext, logo: string | null, tr: Translate) {
  slide.addShape('line', { x: M, y: 6.92, w: W - 2 * M, h: 0, line: { color: BORDER, width: 0.75 } });
  const left = logo ? M + 0.4 : M;
  if (logo)
    slide.addImage({
      data: logo,
      x: M,
      y: 7.0,
      w: 0.28,
      h: 0.28,
      sizing: { type: 'contain', w: 0.28, h: 0.28 },
    });
  slide.addText(`${ctx.holdingName}  ·  ${tr('export.deliverable.confidential')}`, {
    x: left,
    y: 7.0,
    w: 8,
    h: 0.28,
    fontFace: FONT,
    fontSize: 8,
    color: TEXT_3,
    valign: 'middle',
  });
  slide.slideNumber = {
    x: W - M - 1,
    y: 7.0,
    w: 1,
    h: 0.28,
    fontFace: FONT,
    fontSize: 8,
    color: TEXT_3,
    align: 'right',
  };
}

/** Cover, on paper as the application's pages: kicker, serif title, ink rule, details, mention. */
export function cover(
  pptx: PptxGenJS,
  o: { title: string; ctx: ExportContext; logo: string | null },
  tr: Translate,
) {
  const { ctx } = o;
  const slide = paperSlide(pptx);
  if (o.logo)
    slide.addImage({
      data: o.logo,
      x: W - M - 1.1,
      y: 0.6,
      w: 1.1,
      h: 1.1,
      sizing: { type: 'contain', w: 1.1, h: 1.1 },
    });
  slide.addText(ctx.holdingName.toUpperCase(), {
    x: 1,
    y: 1.9,
    w: 9,
    h: 0.4,
    fontFace: FONT,
    fontSize: 12,
    bold: true,
    color: KICKER,
    charSpacing: 2,
  });
  slide.addText(o.title, {
    x: 1,
    y: 2.4,
    w: 10.5,
    h: 2,
    fontFace: TITLE_FONT,
    fontSize: titleSize(o.title, [40, 32, 26]),
    bold: true,
    color: INK,
    valign: 'top',
    fit: 'shrink',
  });
  slide.addShape('line', { x: 1, y: 4.6, w: W - 2, h: 0, line: { color: INK, width: 1.5 } });
  const lines = [
    tr('export.deliverable.generated', { date: day(ctx.generatedAt) }),
    `${tr('export.cover.author')} : ${ctx.author}  ·  ${tr('export.cover.currency')} : ${ctx.currency}`,
    ...(ctx.maskNames ? [tr('export.cover.masked')] : []),
  ];
  slide.addText(lines.join('\n'), {
    x: 1,
    y: 4.8,
    w: 10,
    h: 1,
    fontFace: FONT,
    fontSize: 12,
    color: TEXT_2,
    valign: 'top',
    lineSpacingMultiple: 1.3,
  });
  slide.addText(
    `${tr('export.deliverable.confidential')}  ·  ${tr('export.deliverable.draft')}`.toUpperCase(),
    {
      x: 1,
      y: 6.7,
      w: 10,
      h: 0.3,
      fontFace: FONT,
      fontSize: 9,
      bold: true,
      color: TEXT_3,
      charSpacing: 1.5,
    },
  );
}
