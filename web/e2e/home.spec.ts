import { expect, test, type Page } from '@playwright/test';

const THIN = ' ';

async function openHome(page: Page, theme?: 'light' | 'dark') {
  if (theme) {
    await page.addInitScript((t) => {
      if (!localStorage.getItem('consolida.theme')) localStorage.setItem('consolida.theme', t);
    }, theme);
  }
  await page.goto('/');
  await expect(page.getByTestId('allocation-total')).toBeVisible();
  await expect(page.getByTestId('allocation-medicine')).toHaveText(`543${THIN}478,26`);
}

test.describe('Hello Consolida', () => {
  test('shows the allocation computed by the WASM core, to the cent', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text());
    });

    await openHome(page);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Bienvenue dans Consolida');
    await expect(page.getByTestId('allocation-engineering')).toHaveText(`304${THIN}347,83`);
    await expect(page.getByTestId('allocation-architecture')).toHaveText(`152${THIN}173,91`);
    await expect(page.getByTestId('allocation-total')).toHaveText(`1${THIN}000${THIN}000,00`);
    await expect(page.getByTestId('status-card')).toContainText('WebAssembly');
    expect(errors).toEqual([]);
  });

  test('sends no request outside the machine (rule C2)', async ({ page }) => {
    const external: string[] = [];
    page.on('request', (r) => {
      const url = new URL(r.url());
      if (!['localhost', '127.0.0.1'].includes(url.hostname) && url.protocol !== 'data:') {
        external.push(r.url());
      }
    });
    await openHome(page);
    expect(external).toEqual([]);
  });

  test('switches between light and dark themes and remembers the choice', async ({ page }) => {
    await openHome(page, 'light');
    const html = page.locator('html');
    await expect(html).toHaveAttribute('data-theme', 'light');

    await page.getByTestId('theme-switch').getByRole('radio', { name: 'Sombre' }).click();
    await expect(html).toHaveAttribute('data-theme', 'dark');
    const background = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    expect(background).toBe('rgb(10, 13, 20)');

    await page.reload();
    await expect(html).toHaveAttribute('data-theme', 'dark');
  });

  test('switches the language to English without any hard-coded text left', async ({ page }) => {
    await openHome(page);
    await page.getByTestId('language-switch').getByRole('radio', { name: 'EN' }).click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Welcome to Consolida');
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
    await expect(page.getByTestId('allocation-card')).toContainText('Allocation to the cent');
  });

  test('theme switch is fully usable with the keyboard', async ({ page }) => {
    await openHome(page, 'light');
    const selected = page.getByTestId('theme-switch').getByRole('radio', { checked: true });
    await selected.focus();
    await page.keyboard.press('ArrowRight');
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    await expect(page.getByTestId('theme-switch').getByRole('radio', { name: 'Sombre' })).toBeFocused();
  });
});

test.describe('screenshots', () => {
  for (const theme of ['light', 'dark'] as const) {
    test(`home — ${theme}`, async ({ page }, testInfo) => {
      await page.emulateMedia({ reducedMotion: 'reduce' });
      await openHome(page, theme);
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({
        path: `e2e/__screenshots__/current/home-${testInfo.project.name}-${theme}.png`,
        fullPage: true,
      });
    });
  }
});
