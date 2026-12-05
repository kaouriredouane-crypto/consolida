import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** v0.8.1 acceptance: custom KPIs, account groups, targets and benchmarks, reading by entity and BU (EX-K03). */
test.describe('Éditeur de KPI et cibles', () => {
  test.skip(({ isMobile }) => isMobile, 'parcours de saisie testé sur PC');

  test('creates a custom KPI with a checked formula and finds it on the KPI page', async ({ page }) => {
    await open(page, '/settings/kpi');
    await expect(page.getByTestId('kpiGroups-table')).toContainText('VACATIONS');
    await page.getByTestId('customKpis-add').click();
    const form = page.getByTestId('customKpis-form');
    await form.getByTestId('field-code').fill('PAYROLL_STUDENT');
    await form.getByTestId('field-sector').selectOption('HIGHER_EDUCATION');
    await form.getByTestId('field-labelFr').fill('Masse salariale par étudiant');
    await form.getByTestId('field-labelEn').fill('Payroll per student');
    await form.getByTestId('field-unit').selectOption('MONEY_PER_UNIT');
    await form.getByTestId('field-per').selectOption('STUDENT');
    await form.getByTestId('field-direction').selectOption('DOWN');
    // A typo is reported with its position, before saving.
    await form.getByTestId('field-formula').fill('SAFE_DIV(FAM("PERSONEL"), AVG(DRV("STUDENTS")))');
    await expect(form.getByTestId('formula-error')).toContainText('Famille inconnue : PERSONEL');
    await form.getByTestId('field-formula').fill('SAFE_DIV(FAM("PERSONNEL"), AVG(DRV("STUDENTS")))');
    await expect(form.getByTestId('formula-ok')).toBeVisible();
    await expect(form.getByTestId('formula-value')).toContainText('MAD');
    await form.getByTestId('form-save').click();
    await expect(page.getByTestId('customKpis-table')).toContainText('Masse salariale par étudiant');

    await page.goto('/#/kpi');
    const higher = page.getByTestId('kpi-section-HIGHER_EDUCATION-grid');
    const card = higher.getByRole('article', { name: 'Masse salariale par étudiant' });
    await expect(card).toContainText('MAD');
    await card.getByRole('button').click();
    const fiche = page.getByTestId('kpi-fiche');
    await expect(fiche).toContainText('KPI personnalisé');
    await expect(fiche.getByTestId('kpi-fiche-formula')).toContainText('FAM("PERSONNEL")');
    await expect(fiche.getByTestId('kpi-detail-entity')).toHaveCount(2);
  });

  test('a target per entity colours the card and the table by entity and BU', async ({ page }) => {
    await open(page, '/settings/kpi');
    await page.getByTestId('kpiTargets-add').click();
    const form = page.getByTestId('kpiTargets-form');
    await form.getByTestId('field-kpi').selectOption('VACATION_COST_SHARE');
    await form.getByTestId('field-target').fill('20');
    await form.getByTestId('field-benchmark').fill('25');
    await form.getByTestId('field-benchmarkSource').fill('Étude sectorielle 2026');
    await form.getByTestId('form-save').click();
    await expect(page.getByTestId('kpiTargets-table')).toContainText('Toutes entités');
    // An entity target that replaces it for UB.
    await page.getByTestId('kpiTargets-add').click();
    await form.getByTestId('field-kpi').selectOption('VACATION_COST_SHARE');
    await form.getByTestId('field-entity').selectOption('UB');
    await form.getByTestId('field-target').fill('99');
    await form.getByTestId('form-save').click();
    await expect(page.getByTestId('kpiTargets-table').getByRole('row')).toHaveCount(3);

    await page.goto('/#/kpi');
    const higher = page.getByTestId('kpi-section-HIGHER_EDUCATION-grid');
    const card = higher.getByRole('article', { name: 'Part des vacations dans le coût pédagogique' });
    await expect(card.getByTestId('kpi-target')).toContainText('Cible 20,0 %');
    await expect(card.getByTestId('kpi-target-status')).toBeVisible();
    await expect(card.getByTestId('kpi-benchmark')).toContainText('Étude sectorielle 2026');
    await card.getByRole('button').click();
    const fiche = page.getByTestId('kpi-fiche');
    const table = fiche.getByTestId('kpi-detail-table');
    await expect(table.getByTestId('kpi-detail-entity')).toHaveCount(2);
    await expect(table.getByTestId('kpi-detail-entity').nth(1)).toContainText('99,0 %');
    await expect(table.getByTestId('kpi-detail-entity').nth(1)).toContainText('Hors tolérance');
    await expect(fiche.getByTestId('kpi-fiche-benchmark')).toContainText('25,0 %');
  });

  test('the programme margin is read by filière', async ({ page }) => {
    await open(page, '/kpi');
    await page
      .getByTestId('kpi-section-HIGHER_EDUCATION-grid')
      .getByRole('article', { name: 'Marge par filière' })
      .getByRole('button')
      .click();
    const table = page.getByTestId('kpi-fiche').getByTestId('kpi-detail-table');
    await expect(table.getByTestId('kpi-detail-entity')).toHaveCount(2);
    expect(await table.getByTestId('kpi-detail-bu').count()).toBeGreaterThanOrEqual(4);
    await expect(table).toContainText('%');
  });

  test('an entity controller reads the KPI settings without editing them', async ({ page }) => {
    await open(page, '/settings/kpi');
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/settings/kpi');
    await expect(page.getByTestId('settings-readonly')).toBeVisible();
    await expect(page.getByTestId('kpiGroups-table')).toBeVisible();
    await expect(page.getByTestId('customKpis-add')).toHaveCount(0);
    await page.goto('/#/kpi');
    await expect(page.getByTestId('kpi-section-HIGHER_EDUCATION')).toBeVisible();
    await expect(page.getByTestId('kpis-editor-link')).toHaveCount(0);
  });
});
