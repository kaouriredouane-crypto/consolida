import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Phase 3 acceptance on the demo project, through the engine (WASM core). */
test.describe('consolidation', () => {
  test('the reciprocity gap is isolated and traced to its source', async ({ page }) => {
    await open(page, '/consolidation');
    await expect(page.getByTestId('conso-pnl')).toBeVisible();
    // The deliberate gap HO → CC is on its own line.
    const gapLine = page.getByTestId('conso-family-IC_DIFF');
    await expect(gapLine).toBeVisible();
    await page
      .getByTestId('conso-tabs')
      .getByRole('radio', { name: /Réciprocité/ })
      .click();
    const over = page.locator('[data-testid="reciprocity-row"][data-status="OVER_THRESHOLD"]');
    await expect(over.first()).toBeVisible();
    await expect(over.first()).toContainText('Clinique');
    // Back to the income statement: the gap drills down to reclassified lines.
    await page
      .getByTestId('conso-tabs')
      .getByRole('radio', { name: /Compte de résultat/ })
      .click();
    await gapLine.getByRole('button').first().click();
    await expect(page.getByTestId('conso-drill')).toBeVisible();
    await expect(page.locator('[data-testid="drill-line"][data-origin="IC_RECLASS"]').first()).toBeVisible();
  });

  test('BUs with charges only are left out of the margin, allocation moves them', async ({ page }) => {
    await open(page, '/consolidation');
    await expect(page.getByTestId('coverage-charges-only').first()).toBeVisible();
    await expect(page.getByTestId('conso-family-ALLOCATED')).toHaveCount(0);
    await page.getByTestId('conso-allocation').getByRole('radio', { name: 'Après' }).click();
    await expect(page.getByTestId('conso-family-ALLOCATED')).toBeVisible();
    await page.getByTestId('conso-tabs').getByRole('radio', { name: 'Répartitions' }).click();
    await expect(page.getByTestId('allocation-step').first()).toBeVisible();
    // The total does not move with allocation (no cent created).
    await page
      .getByTestId('conso-tabs')
      .getByRole('radio', { name: /Compte de résultat/ })
      .click();
    const after = (await page.getByTestId('conso-total').textContent()) ?? '';
    await page.getByTestId('conso-allocation').getByRole('radio', { name: 'Avant' }).click();
    await expect(page.getByTestId('conso-family-ALLOCATED')).toHaveCount(0);
    await expect(page.getByTestId('conso-total')).toHaveText(after, { useInnerText: false });
  });

  test('an imported figure drills down to its batch and row', async ({ page }) => {
    await open(page, '/consolidation');
    const revenue = page.getByTestId('conso-family-REVENUE');
    await revenue.getByRole('button', { expanded: false }).click();
    await page.locator('[data-testid="conso-pnl"] tbody tr').nth(1).getByRole('button').first().click();
    const line = page.locator('[data-testid="drill-line"][data-origin="FACT"]').first();
    await expect(line).toBeVisible();
    await expect(line).toContainText(/Lot n° \d+, ligne \d+/);
  });

  test('a scoped controller only sees their entity', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/consolidation');
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/consolidation');
    await expect(page.getByTestId('conso-pnl')).toBeVisible();
    const options = page.getByTestId('conso-perimeter').locator('option');
    await expect(options).toHaveCount(2);
    await page
      .getByTestId('conso-tabs')
      .getByRole('radio', { name: /Réciprocité/ })
      .click();
    await expect(page.getByTestId('reciprocity-row')).toHaveCount(0);
  });

  test('fits a phone screen', async ({ page, isMobile }) => {
    test.skip(!isMobile, 'mobile only');
    await open(page, '/consolidation');
    await expect(page.getByTestId('conso-pnl')).toBeVisible();
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(overflow).toBeLessThanOrEqual(0);
  });
});
