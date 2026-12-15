import { readFileSync, writeFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import JSZip from 'jszip';
import { PDFDocument } from 'pdf-lib';
import * as XLSX from 'xlsx';
import { mismatches } from '../src/features/export/formula-check';
import { open, signInAs } from './helpers';

const PAGES: [string, string][] = [
  ['/', 'Indicateurs clés'],
  ['/pnl', 'Compte de résultat consolidé'],
  ['/bridge', 'Par poste'],
  ['/heatmap', 'Écart'],
  ['/trends', "Atterrissage de l'exercice"],
  ['/axes', ''],
  ['/kpi', 'Tous secteurs'],
  ['/controls', 'Contrôles et qualité'],
  ['/lines', ''],
  ['/views', ''],
  ['/balance', 'Balance par entité'],
  ['/statements', 'Bilan – actif'],
  ['/cgnc-dashboard', 'Tableau de bord consolidé'],
  ['/treasury', 'Indicateurs à la clôture'],
  ['/treasury-plan', 'Plan de trésorerie'],
  ['/assets', 'Tableau des immobilisations'],
  ['/statutory', 'Périmètre'],
  ['/ifrs', 'Propositions'],
  ['/ifrs-statements', ''],
];

/** Exports the page shown and reads the workbook. */
async function exportXlsx(page: Page, mask = true): Promise<{ name: string; wb: XLSX.WorkBook }> {
  await page.getByTestId('export-menu').click();
  if (!mask) await page.getByTestId('export-mask').uncheck();
  const download = page.waitForEvent('download');
  await page.getByTestId('export-xlsx').click();
  const file = await download;
  const bytes = readFileSync(await file.path());
  if (process.env.EXPORT_DIR) writeFileSync(`${process.env.EXPORT_DIR}/${file.suggestedFilename()}`, bytes);
  const wb = XLSX.read(bytes, { type: 'buffer', cellFormula: true, sheetStubs: true });
  return { name: file.suggestedFilename(), wb };
}

/** Every cell, without an untranslated key; each formula gives back the core's value. */
function texts(wb: XLSX.WorkBook): string[] {
  const out: string[] = [];
  for (const name of wb.SheetNames) {
    for (const [ref, cell] of Object.entries(wb.Sheets[name] ?? {})) {
      if (ref.startsWith('!')) continue;
      const c = cell as XLSX.CellObject;
      if (c.t !== 'z') out.push(String(c.v));
    }
  }
  expect(mismatches(wb)).toEqual([]);
  return out;
}

test.describe('Exports Excel (EX-E03, EX-E04)', () => {
  test.skip(({ isMobile }) => isMobile, 'downloads are checked on the desktop');

  test('each dashboard page exports a workbook: cover, one sheet per view, formulas giving the core values', async ({
    page,
  }) => {
    test.setTimeout(240_000);
    for (const [path, sheet] of PAGES) {
      await open(page, path);
      await expect(page.getByTestId('export-menu')).toBeVisible({ timeout: 15_000 });
      const { name, wb } = await exportXlsx(page);
      expect(name, path).toMatch(/^Groupe_Atlas_.+_\d{4}-\d{2}-\d{2}\.xlsx$/);
      expect(wb.SheetNames[0], path).toBe('Sommaire');
      expect(wb.SheetNames.length, path).toBeGreaterThan(1);
      if (sheet) expect(wb.SheetNames, path).toContain(sheet);
      const all = texts(wb);
      for (const v of all) expect(v, `${path}: ${v}`).not.toMatch(/^[a-z]+(\.[a-zA-Z0-9_]+){1,4}$/);
      // Every view sheet ends with its source line, in column B under the table.
      const second = wb.Sheets[wb.SheetNames[1] ?? ''] ?? {};
      const column = Object.entries(second)
        .filter(([ref]) => /^B\d+$/.test(ref))
        .map(([, c]) => String((c as XLSX.CellObject).v ?? ''));
      expect(
        column.some((v) => v.startsWith('Source')),
        path,
      ).toBe(true);
    }
  });

  test('names are replaced by codes unless the option is unticked', async ({ page }) => {
    await open(page, '/controls');
    const masked = await exportXlsx(page);
    const cover = masked.wb.Sheets['Sommaire'];
    expect(cover?.['D7']?.v).toBe('U01');
    expect(texts(masked.wb).join(' ')).not.toContain('Administrateur groupe');
    const named = await exportXlsx(page, false);
    expect(named.wb.Sheets['Sommaire']?.['D7']?.v).toBe('Administrateur groupe');
  });

  test('direction may not export; an entity controller exports its own scope only', async ({ page }) => {
    await open(page, '/pnl');
    await signInAs(page, 'direction');
    await page.goto('/#/pnl');
    await expect(page.locator('main h1')).toBeVisible();
    await expect(page.getByTestId('export-menu')).toHaveCount(0);

    await signInAs(page, 'ctrl.ua');
    for (const path of ['/heatmap', '/controls']) {
      await page.goto(`/#${path}`);
      await expect(page.getByTestId('export-menu')).toBeVisible({ timeout: 15_000 });
      const all = texts((await exportXlsx(page)).wb).join(' ');
      if (path === '/heatmap') expect(all, path).toContain('Université Atlas');
      for (const other of ['Clinique Atlas Anfa', "École Atlas d'Architecture"])
        expect(all, path).not.toContain(other);
    }
  });
});

/** Exports the page shown as PowerPoint and lists the parts of the file. */
async function exportPptx(page: Page): Promise<{ name: string; zip: JSZip; bytes: Buffer }> {
  await page.getByTestId('export-menu').click();
  const download = page.waitForEvent('download');
  await page.getByTestId('export-pptx').click();
  const file = await download;
  const bytes = readFileSync(await file.path());
  return { name: file.suggestedFilename(), zip: await JSZip.loadAsync(bytes), bytes };
}

const parts = (zip: JSZip, re: RegExp) => Object.keys(zip.files).filter((n) => re.test(n));

test.describe('Exports et données personnelles (loi 09-08)', () => {
  test.skip(({ isMobile }) => isMobile, 'downloads are checked on the desktop');

  test('an entity controller exports every page without any individual salary', async ({ page }) => {
    test.setTimeout(240_000);
    // Monthly gross salaries of the demo staff register (MAD) and their codes.
    const salaries = [
      68_000, 42_000, 24_000, 55_000, 38_000, 27_000, 16_500, 31_000, 19_000, 47_000, 29_500, 14_000,
    ];
    await open(page, '/');
    await signInAs(page, 'ctrl.ua');
    let exported = 0;
    const skipped: string[] = [];
    for (const [path] of PAGES) {
      await page.goto(`/#${path}`);
      await expect(page.locator('main h1')).toBeVisible();
      const menu = page.getByTestId('export-menu');
      const shown = await menu
        .waitFor({ state: 'visible', timeout: 10_000 })
        .then(() => true)
        .catch(() => false);
      if (!shown) {
        skipped.push(path);
        continue;
      }
      const { wb } = await exportXlsx(page);
      exported += 1;
      for (const name of wb.SheetNames) {
        for (const [ref, cell] of Object.entries(wb.Sheets[name] ?? {})) {
          if (ref.startsWith('!')) continue;
          const v = (cell as XLSX.CellObject).v;
          expect(String(v), `${path} ${name}!${ref}`).not.toMatch(/^S-[HUBC]\d{2}$/);
          if (typeof v === 'number') expect(salaries, `${path} ${name}!${ref}`).not.toContain(v);
        }
      }
    }
    expect(exported, skipped.join(' ')).toBeGreaterThan(10);
    // The teaching budget workbook holds individual salaries: no export button.
    await page.goto('/#/pedagogy');
    await expect(page.locator('main h1')).toBeVisible();
    await expect(page.getByTestId('pedagogy-export')).toHaveCount(0);
  });
});

test.describe('Exports PowerPoint (EX-E02)', () => {
  test.skip(({ isMobile }) => isMobile, 'downloads are checked on the desktop');

  test('each dashboard page exports slides: cover, message titles, native charts and tables', async ({
    page,
  }, info) => {
    test.setTimeout(300_000);
    for (const [path] of PAGES) {
      await open(page, path);
      await expect(page.getByTestId('export-menu')).toBeVisible({ timeout: 15_000 });
      const { name, zip, bytes } = await exportPptx(page);
      expect(name, path).toMatch(/^Groupe_Atlas_.+_\d{4}-\d{2}-\d{2}\.pptx$/);
      writeFileSync(info.outputPath(name), bytes);
      const slides = parts(zip, /^ppt\/slides\/slide\d+\.xml$/);
      expect(slides.length, path).toBeGreaterThan(1);
      for (const slide of slides) {
        const xml = (await zip.file(slide)?.async('string')) ?? '';
        for (const [, t] of xml.matchAll(/<a:t>([^<]*)<\/a:t>/g))
          expect(t, `${path} ${slide}`).not.toMatch(/^[a-z]+(\.[a-zA-Z0-9_]+){1,4}$/);
      }
      const cover = (await zip.file('ppt/slides/slide1.xml')?.async('string')) ?? '';
      expect(cover, path).toMatch(/Groupe Atlas/i);
      expect(cover, path).toContain('U01');
      const charts = parts(zip, /^ppt\/charts\/chart\d+\.xml$/);
      if (['/', '/bridge', '/trends', '/axes'].includes(path)) expect(charts.length, path).toBeGreaterThan(0);
      for (const chart of charts) {
        const xml = (await zip.file(chart)?.async('string')) ?? '';
        expect(xml, `${path} ${chart}`).not.toContain('<c:v></c:v>');
        // Editable: the data of every chart is embedded as a workbook.
        expect(xml, `${path} ${chart}`).toContain('<c:externalData');
      }
    }
  });
});

test.describe('Exports PDF (EX-E01)', () => {
  test.skip(({ isMobile }) => isMobile, 'downloads are checked on the desktop');

  test('each dashboard page exports an A4 landscape report: cover, contents, pages, page numbers', async ({
    page,
  }, info) => {
    test.setTimeout(300_000);
    for (const [path] of PAGES) {
      await open(page, path);
      await expect(page.getByTestId('export-menu')).toBeVisible({ timeout: 15_000 });
      await page.getByTestId('export-menu').click();
      const download = page.waitForEvent('download');
      await page.getByTestId('export-pdf').click();
      const file = await download;
      const name = file.suggestedFilename();
      expect(name, path).toMatch(/^Groupe_Atlas_.+_\d{4}-\d{2}-\d{2}\.pdf$/);
      const bytes = readFileSync(await file.path());
      writeFileSync(info.outputPath(name), bytes);
      const doc = await PDFDocument.load(bytes);
      expect(doc.getPageCount(), path).toBeGreaterThan(2);
      const first = doc.getPage(0);
      expect(first.getWidth(), path).toBeGreaterThan(first.getHeight());
      expect(doc.getAuthor(), path).toBe('U01');
      expect(doc.getTitle(), path).toContain('Groupe Atlas');
    }
  });
});
