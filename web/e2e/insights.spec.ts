import { expect, test, type Page } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Phase 4 (v0.5.2) acceptance: sector KPIs, line reporting, view builder, palette, mobile (EX-D07, D11 to D13, U01). */

async function openPalette(page: Page) {
  const search = page.getByPlaceholder('Rechercher une page');
  await expect(async () => {
    if (!(await search.isVisible())) await page.keyboard.press('Control+k');
    await expect(search).toBeVisible({ timeout: 1_000 });
  }).toPass({ timeout: 10_000 });
  return search;
}

test.describe('Bibliothèque de KPI (D07)', () => {
  test('sections by sector, cards and an indicator card with its formula', async ({ page, isMobile }) => {
    await open(page, '/kpi');
    await expect(page.getByTestId('kpis-headline')).toContainText('indicateurs');
    for (const sector of ['ALL', 'HIGHER_EDUCATION', 'HEALTH'])
      await expect(page.getByTestId(`kpi-section-${sector}`)).toBeVisible();
    const cards = page.getByTestId(`kpi-section-HEALTH-${isMobile ? 'carousel' : 'grid'}`);
    await expect(cards.getByRole('article', { name: "Taux d'occupation des lits" })).toContainText('%');
    await cards.getByRole('article', { name: "Taux d'occupation des lits" }).getByRole('button').click();
    const fiche = page.getByTestId('kpi-fiche');
    await expect(fiche).toContainText("Journées d'hospitalisation ÷ (lits × jours de la période)");
    await expect(fiche).toContainText('SAFE_DIV(DRV("PATIENT_DAYS"), DRV("BEDS") * DAYS())');
    await expect(fiche).toContainText('Inducteur');
    await expect(fiche).toContainText('Une hausse est favorable.');
    await page.keyboard.press('Escape');
    // Cards of the library that read account groups and other versions.
    const higher = page.getByTestId(`kpi-section-HIGHER_EDUCATION-${isMobile ? 'carousel' : 'grid'}`);
    await expect(higher.getByRole('article', { name: 'Coût pédagogique par étudiant' })).toContainText('MAD');
    await higher
      .getByRole('article', { name: 'Part des vacations dans le coût pédagogique' })
      .getByRole('button')
      .click();
    await expect(fiche).toContainText('Groupe Vacations');
    await expect(fiche).toContainText('À lire par rapport à une cible');
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('kpi-section-ALL-unavailable')).toContainText('Créances clients');
    await expect(page.getByTestId('kpis-editor-link')).toBeVisible();
  });

  test("an entity controller sees only the sectors of the entity's scope", async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is on wider screens');
    await open(page, '/kpi');
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/kpi');
    await expect(page.getByTestId('kpi-section-HIGHER_EDUCATION')).toBeVisible();
    await expect(page.getByTestId('kpi-section-HEALTH')).toHaveCount(0);
  });
});

test.describe('Reporting par poste (D12)', () => {
  test('a family in detail, kept in the address, with drill-down to its lines', async ({ page }) => {
    await open(page, '/lines');
    await page.getByTestId('lines-select').selectOption('F:EXTERNAL');
    await expect(page).toHaveURL(/l=F%3AEXTERNAL|l=F:EXTERNAL/);
    await expect(page.getByTestId('lines-headline')).toContainText('Charges externes');
    await expect(page.getByTestId('lines-charge')).toBeVisible();
    await expect(page.getByTestId('lines-months')).toBeVisible();
    await expect(page.getByTestId('lines-accounts-row').first()).toBeVisible();
    await page.getByTestId('lines-entities-row').first().getByRole('button').click();
    await expect(page.getByTestId('source-drill')).toBeVisible();
    await expect(page.getByTestId('drill-total')).not.toHaveText('');
  });

  test('an account has no account breakdown', async ({ page }) => {
    await open(page, '/lines?l=A:6131');
    await expect(page.getByTestId('lines-headline')).toContainText('Loyers');
    await expect(page.getByTestId('lines-accounts')).toHaveCount(0);
    await expect(page.getByTestId('lines-bus-row').first()).toBeVisible();
  });
});

test.describe('Constructeur de vues (D11)', () => {
  test('builds a view, draws it, saves, reopens and deletes it', async ({ page }) => {
    await open(page, '/views');
    await expect(page.getByTestId('views-row').first()).toBeVisible();
    const entities = await page.getByTestId('views-row').count();
    await page.getByTestId('views-row1').selectOption('BU');
    await expect.poll(() => page.getByTestId('views-row').count()).toBeGreaterThan(entities);
    await page.getByTestId('views-visual').selectOption('BARS');
    await expect(page.getByTestId('views-bars')).toBeVisible();
    await page.getByTestId('views-visual').selectOption('WATERFALL');
    await expect(page.getByTestId('views-waterfall')).toBeVisible();
    await page.getByTestId('views-family-EXTERNAL').click();

    await page.getByTestId('views-save').click();
    await page.getByTestId('views-name').fill('Charges externes par BU');
    await page.getByTestId('views-save-dialog-ok').click();
    const item = page.getByTestId('views-saved-item').filter({ hasText: 'Charges externes par BU' });
    await expect(item).toBeVisible();
    await expect(page).toHaveURL(/v=V\d{4}/);

    // Back to the default view, then reopen the saved one.
    await page.getByTestId('views-row1').selectOption('ENTITY');
    await item.getByRole('button').first().click();
    await expect(page.getByTestId('views-row1')).toHaveValue('BU');
    await expect(page.getByTestId('views-waterfall')).toBeVisible();

    await item.getByTestId('views-delete').click();
    await page.getByRole('button', { name: 'Supprimer', exact: true }).click();
    await expect(page.getByTestId('views-saved-item')).toHaveCount(0);
  });

  test('the auditor reads views without saving them', async ({ page, isMobile }) => {
    test.skip(isMobile, 'the lock button is on wider screens');
    await open(page, '/views');
    await signInAs(page, 'auditeur');
    await page.goto('/#/views');
    await expect(page.getByTestId('views-readonly')).toBeVisible();
    await expect(page.getByTestId('views-save')).toHaveCount(0);
  });
});

test.describe('Palette de commandes (EX-U01)', () => {
  test('opens the reporting of an account and changes the compared version', async ({ page, isMobile }) => {
    test.skip(isMobile, 'keyboard shortcut');
    await open(page, '/');
    let search = await openPalette(page);
    await search.fill('Loyers');
    // The accounts are listed once the chart of accounts is read: wait for
    // the matching entry before validating, or Enter may hit nothing.
    await expect(page.getByRole('option').first()).toContainText('Loyers');
    await page.keyboard.press('Enter');
    await expect(page.locator('main h1')).toHaveText('Reporting par poste');
    await expect(page.getByTestId('lines-headline')).toContainText('Loyers');

    search = await openPalette(page);
    await search.fill('Comparer avec');
    await expect(page.getByRole('option').first()).toBeVisible();
    await page.keyboard.press('Enter');
    await expect(page).toHaveURL(/cmp=/);
  });
});

test.describe('Mobile (D13)', () => {
  test('the tab bar opens the indicators as carousels', async ({ page, isMobile }) => {
    test.skip(!isMobile, 'phone layout');
    await open(page, '/');
    await page.getByTestId('tab-kpi').click();
    await expect(page.locator('main h1')).toHaveText('Indicateurs (KPI)');
    await expect(page.getByTestId('kpi-section-ALL-carousel')).toBeVisible();
  });
});

test.describe('Mobile sans défilement horizontal (D13)', () => {
  for (const path of ['/', '/pnl', '/bridge', '/trends', '/kpi', '/lines', '/views'])
    test(`${path} fits the phone width`, async ({ page, isMobile }) => {
      test.skip(!isMobile, 'phone layout');
      await open(page, path);
      await expect(page.locator('main h1')).toBeVisible();
      await page.waitForTimeout(500);
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(overflow).toBeLessThanOrEqual(0);
    });
});
