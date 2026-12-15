import type PptxGenJS from 'pptxgenjs';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { footer, H, heading, M, titleSize, W } from './layout';
import { BORDER, FONT, INK, TEXT_3, TITLE_FONT } from './palette';

type Translate = (key: string, values?: Record<string, string>) => string;

/**
 * Executive summary: the message title of every slide, in order, with its
 * page — the storyline read on one slide.
 */
export function summary(
  pptx: PptxGenJS,
  items: { title: string; page: number }[],
  o: { tracker: string; accent: string },
  ctx: ExportContext,
  logo: string | null,
  tr: Translate,
) {
  const slide = pptx.addSlide();
  heading(slide, {
    tracker: o.tracker,
    title: tr('export.deliverable.summaryTitle'),
    subtitle: '',
    unit: '',
    source: '',
    accent: o.accent,
  });
  const top = 2.05;
  const rowH = Math.min(0.62, 4.3 / Math.max(items.length, 1));
  items.forEach((it, i) => {
    const y = top + i * rowH;
    slide.addText(String(i + 1).padStart(2, '0'), {
      x: M,
      y,
      w: 0.6,
      h: rowH,
      fontFace: TITLE_FONT,
      fontSize: 18,
      color: o.accent,
      valign: 'middle',
    });
    slide.addText(it.title, {
      x: M + 0.7,
      y,
      w: W - 2 * M - 1.7,
      h: rowH,
      fontFace: FONT,
      fontSize: Math.min(rowH < 0.5 ? 11 : 13, titleSize(it.title, [13, 12, 11])),
      color: INK,
      valign: 'middle',
      fit: 'shrink',
    });
    slide.addText(tr('export.deliverable.pageRef', { n: String(it.page) }), {
      x: W - M - 1,
      y,
      w: 1,
      h: rowH,
      fontFace: FONT,
      fontSize: 10,
      color: TEXT_3,
      align: 'right',
      valign: 'middle',
    });
    slide.addShape('line', { x: M, y: y + rowH, w: W - 2 * M, h: 0, line: { color: BORDER, width: 0.5 } });
  });
  footer(slide, ctx, logo, tr);
}

/** Section divider between the pages of a multi-page export. */
export function divider(
  pptx: PptxGenJS,
  o: { number: number; title: string; accent: string },
  ctx: ExportContext,
  logo: string | null,
  tr: Translate,
) {
  const slide = pptx.addSlide();
  slide.addShape('rect', { x: 0, y: 0, w: 4.2, h: H, fill: { color: o.accent }, line: { color: o.accent } });
  slide.addText(String(o.number).padStart(2, '0'), {
    x: 0.8,
    y: 2.6,
    w: 3,
    h: 1.6,
    fontFace: TITLE_FONT,
    fontSize: 72,
    color: 'FFFFFF',
  });
  slide.addText(o.title, {
    x: 4.8,
    y: 2.8,
    w: 7.8,
    h: 1.4,
    fontFace: TITLE_FONT,
    fontSize: 32,
    color: INK,
    valign: 'middle',
    fit: 'shrink',
  });
  footer(slide, ctx, logo, tr);
}
