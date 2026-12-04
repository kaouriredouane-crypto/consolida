import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import * as XLSX from 'xlsx';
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
];

/** Exports the page shown and reads the workbook. */
async function exportXlsx(page: Page, mask = true): Promise<{ name: string; wb: XLSX.WorkBook }> {
  await page.getByTestId('export-menu').click();
  if (!mask) await page.getByTestId('export-mask').uncheck();
  const download = page.waitForEvent('download');
  await page.getByTestId('export-xlsx').click();
  const file = await download;
  const wb = XLSX.read(readFileSync(await file.path()), { type: 'buffer' });
  return { name: file.suggestedFilename(), wb };
}

/** Every cell: values only, no formula, no untranslated key. */
function texts(wb: XLSX.WorkBook): string[] {
  const out: string[] = [];
  for (const name of wb.SheetNames) {
    for (const [ref, cell] of Object.entries(wb.Sheets[name] ?? {})) {
      if (ref.startsWith('!')) continue;
      const c = cell as XLSX.CellObject;
      expect(c.f, `${name}!${ref}`).toBeUndefined();
      out.push(String(c.v));
    }
  }
  return out;
}

test.describe('Exports Excel (EX-E03, EX-E04)', () => {
  test.skip(({ isMobile }) => isMobile, 'downloads are checked on the desktop');

  test('each dashboard page exports a workbook: cover, one sheet per view, values only', async ({ page }) => {
    test.setTimeout(120_000);
    for (const [path, sheet] of PAGES) {
      await open(page, path);
      await expect(page.getByTestId('export-menu')).toBeVisible({ timeout: 15_000 });
      const { name, wb } = await exportXlsx(page);
      expect(name, path).toMatch(/^Groupe_Atlas_.+_\d{4}-\d{2}-\d{2}\.xlsx$/);
      expect(wb.SheetNames[0], path).toBe('Informations');
      expect(wb.SheetNames.length, path).toBeGreaterThan(1);
      if (sheet) expect(wb.SheetNames, path).toContain(sheet);
      const all = texts(wb);
      for (const v of all) expect(v, `${path}: ${v}`).not.toMatch(/^[a-z]+(\.[a-zA-Z0-9_]+){1,4}$/);
      const second = wb.Sheets[wb.SheetNames[1] ?? ''];
      expect(String(second?.['A3']?.v ?? ''), path).toMatch(/^Source/);
    }
  });

  test('names are replaced by codes unless the option is unticked', async ({ page }) => {
    await open(page, '/controls');
    const masked = await exportXlsx(page);
    const cover = masked.wb.Sheets['Informations'];
    expect(cover?.['B4']?.v).toBe('U01');
    expect(texts(masked.wb).join(' ')).not.toContain('Administrateur groupe');
    const named = await exportXlsx(page, false);
    expect(named.wb.Sheets['Informations']?.['B4']?.v).toBe('Administrateur groupe');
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
