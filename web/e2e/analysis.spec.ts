import { expect, test, type Page } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Phase 3 (v0.4.1) acceptance: variances, effects, landing, comments, workflow. */

/** The analysis follows the common filters: the scope goes through the address. */
async function perimeter(page: Page, entity: string) {
  await page.goto(`/#/analysis?p=E:${entity}`);
  await expect(page.getByTestId('analysis-page')).toBeVisible();
}

async function comment(page: Page, text: string, key = false) {
  const panel = page.getByTestId('comments-panel');
  await expect(panel).toBeVisible();
  await panel.getByTestId('comment-new-body').fill(text);
  if (key) await panel.getByTestId('comment-new-key').check();
  await panel.getByTestId('comment-new-submit').click();
  await expect(panel.getByText(text)).toBeVisible();
  await page.keyboard.press('Escape');
}

/** Submits, comments every blocking account, then validates an entity. */
async function approve(page: Page, entity: string) {
  const row = page.getByTestId(`workflow-row-${entity}`);
  const submit = page.getByTestId(`workflow-submit-${entity}`);
  if (await submit.isVisible()) await submit.click();
  await expect(page.getByTestId(`workflow-validate-${entity}`)).toBeVisible();
  await row.getByRole('button').first().click();
  const pending = page.getByTestId('pending-comments');
  await expect(pending.or(page.getByTestId('pending-none'))).toBeVisible();
  while (await pending.isVisible()) {
    const button = pending.getByRole('button').first();
    const id = (await button.getAttribute('data-testid')) ?? '';
    await button.click();
    await comment(page, `Écart de ${entity} expliqué`);
    // The list is refreshed by the core once the comment is stored.
    await expect(page.getByTestId(id)).toHaveCount(0);
  }
  await page.getByTestId(`workflow-validate-${entity}`).click();
  await expect(row).toContainText('Validé');
}

test.describe('variance analysis', () => {
  test('variances carry their direction, threshold and volume/mix/price effects', async ({ page }) => {
    await open(page, '/analysis');
    await expect(page.getByTestId('variance-table')).toBeVisible();
    await expect(page.getByTestId('variance-family-TOTAL')).toBeVisible();
    await perimeter(page, 'UB');
    await expect(page.getByTestId('over-threshold-6136')).toBeVisible();
    // Tuition fees follow the headcount: the variance splits into three effects.
    await page.getByTestId('vpm-toggle-7111').click();
    const detail = page.getByTestId('vpm-detail');
    await expect(detail).toBeVisible();
    for (const part of ['volume', 'mix', 'price'])
      await expect(detail.getByTestId(`vpm-${part}`)).toBeVisible();
  });

  test('a comment becomes a key message for the management', async ({ page }) => {
    await open(page, '/analysis');
    await perimeter(page, 'UB');
    await page.getByTestId('comment-open-6136').click();
    await comment(page, 'Honoraires de jury en hausse, non récurrents', true);
    await expect(page.getByTestId('comment-open-6136')).toContainText('1');
    await expect(page.getByTestId('key-messages')).toContainText('Honoraires de jury');
  });

  test('the landing offers the three methods, account by account', async ({ page }) => {
    await open(page, '/analysis');
    await page.getByTestId('analysis-tabs').getByRole('radio', { name: 'Atterrissage' }).click();
    await expect(page.getByTestId('landing-table')).toBeVisible();
    await expect(page.getByTestId('landing-status')).toContainText('mois restants');
    const total = (await page.getByTestId('landing-family-TOTAL').textContent()) ?? '';
    await page.getByTestId('landing-method').selectOption('TREND');
    await expect(page.getByTestId('landing-family-TOTAL')).not.toHaveText(total, { useInnerText: false });
    await page.getByTestId('landing-method-7111').selectOption('BUDGET_REMAINING');
    await expect(page.getByTestId('landing-method-7111')).toHaveValue('BUDGET_REMAINING');
  });
});

test.describe('version workflow', () => {
  test('validation needs comments; the version locks and unlocks with a reason', async ({
    page,
    isMobile,
  }) => {
    test.skip(isMobile, 'long desktop flow');
    test.setTimeout(120_000);
    await open(page, '/versions');
    await page.getByTestId('workflow-version-R2027').click();
    await page.getByTestId('workflow-submit-UB').click();
    await page.getByTestId('workflow-validate-UB').click();
    await expect(page.getByTestId('workflow-error')).toContainText('commentaire');
    await expect(page.getByTestId('pending-comments')).toContainText('6136');
    await expect(page.getByTestId('version-lock')).toBeDisabled();
    for (const entity of ['UA', 'UB', 'CC', 'HO']) await approve(page, entity);
    await page.getByTestId('version-lock').click();
    await page.getByTestId('confirm-ok').click();
    await expect(page.getByTestId('locked-banner')).toBeVisible();
    await expect(page.getByTestId('workflow-version-R2027')).toContainText('Verrouillé');
    await page.getByTestId('version-unlock').click();
    await page.getByTestId('unlock-reason').fill('Correction de mars');
    await page.getByTestId('unlock-dialog-ok').click();
    await expect(page.getByTestId('locked-banner')).toHaveCount(0);
    await expect(page.getByTestId('workflow-version-R2027')).toContainText('Validé');
  });

  test('a version is duplicated with its data', async ({ page }) => {
    await open(page, '/versions');
    await page.getByTestId('workflow-version-R2027').click();
    await page.getByTestId('version-duplicate').click();
    await page.getByTestId('duplicate-code').fill('S2027');
    await page.getByTestId('duplicate-label').fill('Scénario prudent');
    await page.getByTestId('duplicate-dialog-ok').click();
    await expect(page.getByTestId('workflow-version-S2027')).toBeVisible();
    await page.getByTestId('workflow-version-S2027').click();
    await expect(page.getByTestId('workflow-row-UA')).toContainText('Brouillon');
  });

  test('an entity controller submits its own entity only', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/versions');
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/versions');
    await expect(page.getByTestId('workflow-entities')).toBeVisible();
    await expect(page.locator('[data-testid^="workflow-row-"]')).toHaveCount(1);
    await expect(page.getByTestId('workflow-submit-UA')).toBeVisible();
    await expect(page.getByTestId('version-lock')).toHaveCount(0);
    await page.getByTestId('workflow-submit-UA').click();
    await expect(page.getByTestId('workflow-row-UA')).toContainText('Soumis');
    await expect(page.getByTestId('workflow-validate-UA')).toHaveCount(0);
  });

  test('the management replies to comments but does not start them', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is in the desktop top bar');
    await open(page, '/analysis');
    await perimeter(page, 'UB');
    await page.getByTestId('comment-open-6136').click();
    await comment(page, 'Jurys de soutenance avancés');
    await signInAs(page, 'direction');
    await page.goto('/#/analysis');
    await perimeter(page, 'UB');
    await page.getByTestId('comment-open-6136').click();
    const panel = page.getByTestId('comments-panel');
    await expect(panel.getByTestId('comment-new-body')).toHaveCount(0);
    await expect(panel).toContainText('La direction répond');
    await panel.getByText('Répondre').first().click();
    await panel.locator('textarea').first().fill('Merci, à suivre au prochain comité');
    await panel.getByRole('button', { name: 'Répondre' }).last().click();
    await expect(panel).toContainText('Merci, à suivre');
  });

  test('fits a phone screen', async ({ page, isMobile }) => {
    test.skip(!isMobile, 'mobile only');
    for (const path of ['/analysis', '/versions']) {
      await open(page, path);
      const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
      expect(overflow).toBeLessThanOrEqual(0);
    }
    // Screen-reader labels of a flagged account must not widen the page.
    await open(page, '/analysis');
    await perimeter(page, 'UB');
    await expect(page.getByTestId('over-threshold-6136')).toBeAttached();
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(overflow).toBeLessThanOrEqual(0);
  });
});
