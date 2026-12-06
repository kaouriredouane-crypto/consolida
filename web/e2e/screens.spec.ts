import { expect, test } from '@playwright/test';
import { open } from './helpers';

test.describe('Synthèse pour la direction (D01)', () => {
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

test.describe('Budget pédagogique, structure, palette', () => {
  test('pedagogy opens on the demo workbooks', async ({ page }) => {
    await open(page, '/pedagogy');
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
      'rgb(22, 20, 15)',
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
    await expect(page.getByTestId('headline-origin')).toHaveText('Title generated from the figures');
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  });

  test('theme switch works with arrow keys', async ({ page }) => {
    await open(page, '/', 'light');
    const html = page.locator('html');
    const light = page.getByTestId('theme-switch').getByRole('radio', { name: 'Clair' });
    // The top bar may render again right after the project is loaded, which
    // drops the focus: focus and press as one step, repeated until the key
    // lands on the focused radio (the press is never sent twice once applied).
    await expect(async () => {
      if ((await html.getAttribute('data-theme')) === 'light') {
        await light.focus();
        await expect(light).toBeFocused({ timeout: 500 });
        await page.keyboard.press('ArrowRight');
      }
      await expect(html).toHaveAttribute('data-theme', 'dark', { timeout: 1000 });
    }).toPass();
    await expect(page.getByTestId('theme-switch').getByRole('radio', { name: 'Sombre' })).toBeFocused();
  });
});
