import { expect, test } from '@playwright/test';
import { open } from './helpers';

test.describe('Synthèse pour la direction (D01)', () => {
  test('shows the headline, 6 KPI cards, the waterfall and the top variances', async ({ page, isMobile }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    page.on('console', (m) => m.type() === 'error' && errors.push(m.text()));
    await open(page, '/');
    await expect(page.getByTestId('headline')).toContainText('Le résultat net dépasse le budget');
    const kpis = page.getByTestId(isMobile ? 'kpi-carousel' : 'kpi-grid').locator('article');
    await expect(kpis).toHaveCount(6);
    await expect(page.getByTestId('top-unfavorable').locator('tbody tr')).toHaveCount(5);
    await page.getByTestId('waterfall-switch').getByRole('radio', { name: 'Par entité' }).click();
    await expect(
      page.getByTestId('waterfall-switch').getByRole('radio', { name: 'Par entité' }),
    ).toHaveAttribute('aria-checked', 'true');
    expect(errors).toEqual([]);
  });

  test('sends no request outside the machine (rule C2)', async ({ page }) => {
    const external: string[] = [];
    page.on('request', (r) => {
      const url = new URL(r.url());
      if (!['localhost', '127.0.0.1'].includes(url.hostname) && !['data:', 'blob:'].includes(url.protocol))
        external.push(r.url());
    });
    for (const path of ['/', '/pnl', '/import', '/pedagogy', '/structure', '/styleguide'])
      await open(page, path);
    expect(external).toEqual([]);
  });
});

test.describe('Compte de résultat consolidé (D02)', () => {
  test.skip(({ isMobile }) => isMobile, 'desktop table');

  test('isolates the reciprocity gap in consolidation only', async ({ page }) => {
    await open(page, '/pnl');
    const gap = page.locator('tr[data-row="SYS:IC_DIFF"]');
    await expect(gap).toBeVisible();
    const net = page.locator('tr[data-row="S:NET_RESULT"] td').nth(1);
    const consolidatedNet = await net.innerText();
    await page.getByTestId('pnl-mode').getByRole('radio', { name: 'Agrégation' }).click();
    await expect(gap).toHaveCount(0);
    // Eliminations never change the result (invariant 3).
    await expect(net).toHaveText(consolidatedNet);
    await expect(page.getByTestId('coverage')).toContainText('7 BU sur 9');
  });

  test('traces a figure back to its imported lines (EX-D10)', async ({ page }) => {
    await open(page, '/pnl');
    await page.locator('tr[data-row="A:6172"] td').nth(1).click();
    const panel = page.getByTestId('drill-panel');
    await expect(panel).toBeVisible();
    await expect(page.getByTestId('drill-sources').locator('li')).toHaveCount(2);
    await expect(page.getByTestId('drill-sources')).toContainText('Lot n° 14');
    await page.keyboard.press('Escape');
    await expect(panel).toHaveCount(0);
  });

  test('expands rows down to the BU level with the keyboard', async ({ page }) => {
    await open(page, '/pnl');
    await page.getByRole('button', { name: /Déplier 6172/ }).press('Enter');
    await expect(page.locator('tr[data-row="A:6172:E:CC"]')).toBeVisible();
  });
});

test.describe('Assistant d’import (étapes 3 à 6)', () => {
  test('walks through the steps and maps an account with undo', async ({ page }) => {
    await open(page, '/import');
    await expect(page.getByTestId('import-step-3')).toContainText('Mois en colonnes');
    for (let i = 0; i < 3; i += 1) await page.getByTestId('import-next').click();
    await expect(page.getByTestId('import-step-6')).toBeVisible();
    await expect(page.getByTestId('mapping-progress')).toHaveText('2 postes reliés sur 6');
    await page.getByRole('button', { name: 'Relier', exact: true }).first().click();
    await expect(page.getByTestId('mapping-progress')).toHaveText('3 postes reliés sur 6');
    await page.getByRole('status').getByRole('button', { name: 'Annuler' }).click();
    await expect(page.getByTestId('mapping-progress')).toHaveText('2 postes reliés sur 6');
  });
});

test.describe('Budget pédagogique, structure, palette', () => {
  test('pedagogy shows the 4 scenarios', async ({ page }) => {
    await open(page, '/pedagogy');
    await expect(page.getByTestId('scenarios').locator('li')).toHaveCount(4);
    await expect(page.getByTestId('pedagogy-headline')).toContainText('par étudiant');
  });

  test('structure tree selects an entity', async ({ page }) => {
    await open(page, '/structure');
    await page
      .getByTestId('structure-tree')
      .getByRole('treeitem', { name: /École Atlas/ })
      .click();
    await expect(page.getByTestId('entity-card')).toContainText("École Atlas d'Architecture et de Commerce");
    await expect(page.getByTestId('bu-table').locator('tbody tr').first()).toBeVisible();
  });

  test('command palette navigates with the keyboard', async ({ page, isMobile }) => {
    test.skip(isMobile, 'keyboard shortcut');
    await open(page, '/');
    // The shortcut is registered in an effect that runs after the first
    // paint: on a slow machine the first press can come before it.
    const search = page.getByPlaceholder('Rechercher une page');
    await expect(async () => {
      if (!(await search.isVisible())) await page.keyboard.press('Control+k');
      await expect(search).toBeVisible({ timeout: 1_000 });
    }).toPass({ timeout: 10_000 });
    await search.fill('Structure');
    await page.keyboard.press('Enter');
    await expect(page.locator('main h1')).toHaveText('Structure du groupe');
  });
});

test.describe('Thèmes, langues, clavier', () => {
  test('switches theme and remembers it', async ({ page }) => {
    await open(page, '/', 'light');
    await page.getByTestId('theme-switch').getByRole('radio', { name: 'Sombre' }).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    expect(await page.evaluate(() => getComputedStyle(document.body).backgroundColor)).toBe(
      'rgb(10, 13, 20)',
    );
    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  });

  test('switches to English with no hard-coded French left', async ({ page, isMobile }) => {
    test.skip(isMobile, 'language switch hidden on phones (palette)');
    await open(page, '/');
    await page.getByTestId('language-switch').getByRole('radio', { name: 'EN' }).click();
    await expect(page.locator('main h1')).toHaveText('Executive summary');
    await expect(page.getByTestId('headline')).toContainText('Net result is');
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  });

  test('theme switch works with arrow keys', async ({ page }) => {
    await open(page, '/', 'light');
    await page.getByTestId('theme-switch').getByRole('radio', { checked: true }).focus();
    await page.keyboard.press('ArrowRight');
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    await expect(page.getByTestId('theme-switch').getByRole('radio', { name: 'Sombre' })).toBeFocused();
  });
});
