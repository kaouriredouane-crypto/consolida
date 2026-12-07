import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { expect, test } from '@playwright/test';
import { markdownToHtml } from './guide-markdown';

/**
 * Builds the PDF of the French user guide (docs/GUIDE_UTILISATEUR.md) for the
 * Release (GUIDE_PDF=1 only). Chromium prints an HTML rendering with the
 * embedded captures and the Inter font: nothing is fetched from the network.
 */
const DOCS = new URL('../../docs/', import.meta.url).pathname;
const OUT = 'e2e/__screenshots__/current/Guide_utilisateur_Consolida.pdf';

test.skip(!process.env.GUIDE_PDF, 'guide PDF: GUIDE_PDF=1 only (Release)');

const font = (weight: number) =>
  readFileSync(
    createRequire(import.meta.url).resolve(`@fontsource/inter/files/inter-latin-${weight}-normal.woff`),
  ).toString('base64');

const serif = readFileSync(
  createRequire(import.meta.url).resolve(
    '@fontsource-variable/source-serif-4/files/source-serif-4-latin-wght-normal.woff2',
  ),
).toString('base64');

// Colours of the « Éditorial de cabinet » charter (DESIGN §2): ink, ink blue,
// oxblood for the editorial marks, warm paper for the asides.
const CSS = `
@font-face { font-family: 'Source Serif 4'; font-weight: 200 900; src: url(data:font/woff2;base64,${serif}) format('woff2'); }
@font-face { font-family: Inter; font-weight: 400; src: url(data:font/woff;base64,${font(400)}) format('woff'); }
@font-face { font-family: Inter; font-weight: 600; src: url(data:font/woff;base64,${font(600)}) format('woff'); }
@page { size: A4; }
body { font-family: Inter, sans-serif; font-size: 10.5pt; line-height: 1.5; color: #18160f; }
h1, h2, h3 { font-family: 'Source Serif 4', Georgia, serif; }
h1 { font-size: 26pt; color: #18160f; margin: 0 0 8pt; }
h2 { font-size: 17pt; break-before: page; border-bottom: 1.5px solid #18160f; padding-bottom: 4pt; }
h3 { font-size: 12.5pt; margin-top: 16pt; }
h2, h3 { font-weight: 600; break-after: avoid; }
a { color: #1f3a5c; text-decoration: none; }
code { font-size: 9.5pt; background: #ece5d7; padding: 0 3px; border-radius: 3px; }
table { width: 100%; border-collapse: collapse; margin: 8pt 0; font-size: 9.5pt; break-inside: avoid; }
th, td { border: 1px solid #d9cfbd; padding: 4pt 6pt; text-align: left; vertical-align: top; }
th { background: #ece5d7; font-weight: 600; }
blockquote { margin: 10pt 0; padding: 6pt 10pt; border-left: 3px solid #7a2e1f; background: #f4efe5; }
blockquote p { margin: 0; }
figure { margin: 10pt 0; break-inside: avoid; text-align: center; }
img { max-width: 100%; border: 1px solid #d9cfbd; border-radius: 4px; }
figcaption { font-size: 8.5pt; color: #6b6457; margin-top: 3pt; }
hr { display: none; }
`;

test('guide utilisateur en PDF', async ({ page }, info) => {
  test.skip(info.project.name !== 'desktop-1440', 'one PDF');
  const source = readFileSync(`${DOCS}GUIDE_UTILISATEUR.md`, 'utf8');
  const image = (src: string) => `data:image/jpeg;base64,${readFileSync(DOCS + src).toString('base64')}`;
  const body = markdownToHtml(source, image);
  await page.setContent(
    `<!doctype html><html lang="fr"><head><meta charset="utf-8"><title>Guide utilisateur de Consolida</title><style>${CSS}</style></head><body>${body}</body></html>`,
  );
  await page.evaluate(() => document.fonts.ready);
  await expect(page.locator('h2')).toHaveCount(13);
  await expect(page.locator('img')).toHaveCount(await page.locator('figure').count());
  await page.pdf({
    path: OUT,
    format: 'A4',
    printBackground: true,
    margin: { top: '18mm', bottom: '20mm', left: '16mm', right: '16mm' },
    displayHeaderFooter: true,
    headerTemplate: '<span></span>',
    footerTemplate:
      '<div style="font-size:8px;color:#6b6457;width:100%;text-align:center">Guide utilisateur de Consolida · page <span class="pageNumber"></span> sur <span class="totalPages"></span></div>',
  });
});
