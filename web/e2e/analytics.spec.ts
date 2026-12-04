import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Phase 4 (v0.5.1) acceptance: bridge, heat map, trends, axes, controls (EX-D03 to D06, D09). */

test.describe('Cascade des écarts (D03)', () => {
  test('the bridge ends on the net result of the statement', async ({ page }) => {
    await open(page, '/pnl?unit=MAD');
    const net = page.locator('tr[data-row="S:NET_RESULT"] td').nth(1);
    await expect(net).not.toHaveText('');
    const statement = (await net.innerText()).trim();
    await page.goto('/#/bridge?unit=MAD');
    await expect(page.getByTestId('bridge-headline')).toBeVisible();
    await expect(page.getByTestId('bridge-chart')).toBeVisible();
    const end = page.getByTestId('bridge-steps').locator('[data-code="COMPARE"]');
    await expect(end).toContainText(statement);
  });

  test('volume, price and mix effects, then a step drills to its lines', async ({ page }) => {
    await open(page, '/bridge');
    await page.getByTestId('bridge-view').getByRole('radio', { name: 'Volume, prix, mix' }).click();
    const steps = page.getByTestId('bridge-steps');
    for (const code of ['REFERENCE', 'VOLUME', 'MIX', 'PRICE', 'OTHER_LINES', 'COMPARE'])
      await expect(steps.locator(`[data-code="${code}"]`)).toBeVisible();
    await expect(page.getByTestId('bridge-vpm')).toBeVisible();
    await page.getByTestId('bridge-view').getByRole('radio', { name: 'Poste' }).click();
    await page.getByTestId('bridge-step').first().click();
    await expect(page.getByTestId('source-drill')).toBeVisible();
    await expect(page.getByTestId('drill-total')).not.toHaveText('');
  });

  test('the landing bridge covers the full year', async ({ page }) => {
    await open(page, '/bridge');
    await page.getByTestId('bridge-target').getByRole('radio', { name: 'Atterrissage' }).click();
    await expect(page.getByTestId('bridge-headline')).toContainText('atterrissage', { ignoreCase: true });
  });
});

test.describe('Carte de chaleur (D04)', () => {
  test('cells carry their status, rows switch to BUs, a cell drills down', async ({ page }) => {
    await open(page, '/heatmap');
    await expect(page.getByTestId('heatmap-headline')).toBeVisible();
    const cells = page.getByTestId('heat-cell');
    await expect(cells.first()).toBeVisible();
    await expect(page.locator('[data-testid="heat-cell"][data-status="UNFAVORABLE"]').first()).toBeVisible();
    await cells.first().click();
    await expect(page.getByTestId('source-drill')).toBeVisible();
    await page.keyboard.press('Escape');
    const entities = await page.getByTestId('heat-row').count();
    await page.getByTestId('heat-rows').getByRole('radio', { name: 'Par BU' }).click();
    await expect.poll(() => page.getByTestId('heat-row').count()).toBeGreaterThan(entities);
  });
});

test.describe('Tendances (D05)', () => {
  test('24 months, a landing and its uncertainty band', async ({ page }) => {
    await open(page, '/trends');
    await expect(page.getByTestId('trends-headline')).toBeVisible();
    await expect(page.getByTestId('trend-chart')).toBeVisible();
    await expect(page.getByTestId('trend-central')).not.toHaveText('');
    await expect(page.getByTestId('trend-band')).toContainText('à');
    await page.getByTestId('trend-months').getByRole('radio', { name: '24 mois' }).click();
    await page.getByTestId('trend-table').locator('summary').click();
    await expect.poll(() => page.getByTestId('trend-table').locator('tbody tr').count()).toBe(24);
  });
});

test.describe('Axes transverses (D06)', () => {
  test('margins by axis value, with their coverage', async ({ page }) => {
    await open(page, '/axes');
    await expect(page.getByTestId('axes-headline')).toBeVisible();
    await expect(page.getByTestId('axes-bars')).toBeVisible();
    await expect(page.getByTestId('axes-row').first()).toBeVisible();
    await page.getByTestId('axes-open').first().click();
    await expect(page.getByTestId('source-drill')).toBeVisible();
  });
});

test.describe('Contrôles et qualité (D09)', () => {
  test('seven checks, each linked to its detail', async ({ page }) => {
    await open(page, '/controls');
    await expect(page.getByTestId('controls-headline')).toBeVisible();
    await expect(page.getByTestId('control-check')).toHaveCount(7);
    await expect(page.locator('[data-testid="control-check"][data-code="AUDIT"]')).toHaveAttribute(
      'data-status',
      'OK',
    );
    await page.locator('[data-testid="control-check"][data-code="RECIPROCITY"]').click();
    await expect(page.getByTestId('control-section-RECIPROCITY')).toBeInViewport();
  });

  test('an entity controller cannot read the audit log', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is on wider screens');
    await open(page, '/controls');
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/controls');
    await expect(page.locator('[data-testid="control-check"][data-code="AUDIT"]')).toHaveAttribute(
      'data-status',
      'UNAVAILABLE',
    );
    await expect(page.getByTestId('control-audit')).toContainText('ne permet pas');
  });
});
