import { expect, test } from '@playwright/test';
import { createProject, open } from './helpers';

/** EX-F04: first-setup assistant, five skippable steps. */
test.describe('assistant de premier paramétrage', () => {
  test.skip(({ isMobile }) => isMobile, 'parcours de saisie testé sur PC');

  test('les cinq étapes créent holding, entité, BU, plan de postes et utilisateur', async ({ page }) => {
    test.setTimeout(120_000);
    await createProject(page, 'Groupe Essai');
    const wizard = page.getByTestId('setup-wizard');

    await wizard.getByTestId('setup-holding-name').fill('Groupe Essai Renommé');
    await wizard.getByRole('button', { name: 'Enregistrer' }).click();
    await wizard.getByTestId('setup-next').click();

    await wizard.getByTestId('setup-entity-code').fill('UNI');
    await wizard.getByTestId('setup-entity-name').fill('Université Essai');
    await wizard.getByTestId('setup-entity-add').click();
    await expect(wizard.getByTestId('setup-existing')).toContainText('UNI · Université Essai');
    await wizard.getByTestId('setup-next').click();

    await wizard.getByTestId('setup-bu-code').fill('MED');
    await wizard.getByTestId('setup-bu-name').fill('Médecine');
    await wizard.getByTestId('setup-bu-add').click();
    await expect(wizard.getByTestId('setup-existing')).toContainText('MED · Médecine (UNI)');
    await wizard.getByTestId('setup-next').click();

    // Proposed template follows the sector of the entity.
    await expect(wizard.getByTestId('template-HIGHER_EDUCATION')).toBeChecked();
    await expect(wizard.getByTestId('template-CLINIC')).not.toBeChecked();
    await wizard.getByTestId('template-apply').click();
    await expect(wizard.getByRole('status')).toContainText('ajoutés');
    await wizard.getByTestId('setup-next').click();

    await wizard.getByTestId('setup-user-login').fill('ctrl.essai');
    await wizard.getByTestId('setup-user-name').fill('Contrôleur Essai');
    await wizard.getByTestId('setup-user-add').click();
    await expect(wizard.getByTestId('setup-user-created')).toContainText('ctrl.essai');
    await wizard.getByTestId('setup-finish').click();
    await expect(wizard).toHaveCount(0);

    // The work is in the project, and the assistant does not come back.
    await page.goto('/#/settings/accounts');
    await expect(page.getByTestId('accounts-table')).toContainText('Frais de scolarité');
    await expect(page.locator('aside')).toContainText('Groupe Essai Renommé');
    await expect(page.getByTestId('setup-wizard')).toHaveCount(0);
  });

  test('un groupe mixte combine les modèles de ses secteurs sans perdre de poste', async ({ page }) => {
    test.setTimeout(120_000);
    await createProject(page, 'Groupe Mixte');
    const wizard = page.getByTestId('setup-wizard');
    await wizard.getByTestId('setup-next').click();

    await wizard.getByTestId('setup-entity-code').fill('UNI');
    await wizard.getByTestId('setup-entity-name').fill('Université');
    await wizard.getByTestId('setup-entity-add').click();
    await expect(wizard.getByTestId('setup-existing')).toContainText('UNI');
    await wizard.getByTestId('setup-entity-code').fill('CLI');
    await wizard.getByTestId('setup-entity-name').fill('Clinique');
    await wizard.getByTestId('setup-entity-sector').selectOption('HEALTH');
    await wizard.getByTestId('setup-entity-add').click();
    await expect(wizard.getByTestId('setup-existing')).toContainText('CLI');
    await wizard.getByTestId('setup-next').click();
    await wizard.getByTestId('setup-next').click();

    // One template per sector present, both ticked, merged into one chart.
    await expect(wizard.getByTestId('template-HIGHER_EDUCATION')).toBeChecked();
    await expect(wizard.getByTestId('template-CLINIC')).toBeChecked();
    await expect(wizard.getByTestId('template-CGNC_SIMPLIFIED')).not.toBeChecked();
    await wizard.getByTestId('template-apply').click();
    await expect(wizard.getByRole('status')).toContainText('ajoutés');
    await wizard.getByTestId('setup-next').click();
    await wizard.getByTestId('setup-finish').click();
    await expect(wizard).toHaveCount(0);

    await page.goto('/#/settings/accounts');
    const table = page.getByTestId('accounts-table');
    for (const label of [
      'Frais de scolarité',
      'Hospitalisation',
      'Médicaments',
      'Fournitures pédagogiques',
      'Rémunérations des soignants',
      'Rémunérations des enseignants permanents',
    ]) {
      await expect(table).toContainText(label);
    }

    // The same templates can be added later from the chart of accounts.
    await page.getByTestId('accounts-templates').click();
    const panel = page.getByTestId('accounts-templates-panel');
    await panel.getByTestId('template-CGNC_SIMPLIFIED').check();
    await panel.getByTestId('template-HIGHER_EDUCATION').uncheck();
    await panel.getByTestId('template-CLINIC').uncheck();
    await panel.getByTestId('template-apply').click();
    await expect(panel.getByRole('status')).toContainText('ajoutés');
    await page.keyboard.press('Escape');
    await expect(table).toContainText('Produits financiers');
    await expect(table).toContainText('Produits non courants');
  });

  test('le projet de démonstration n’affiche pas l’assistant', async ({ page }) => {
    await open(page, '/');
    await expect(page.getByTestId('setup-wizard')).toHaveCount(0);
  });
});
