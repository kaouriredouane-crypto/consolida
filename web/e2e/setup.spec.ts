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

    // Proposed template follows the sector of the first entity.
    await expect(wizard.getByTestId('setup-template-HIGHER_EDUCATION')).toHaveAttribute(
      'aria-checked',
      'true',
    );
    await wizard.getByTestId('setup-template-apply').click();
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

  test('le projet de démonstration n’affiche pas l’assistant', async ({ page }) => {
    await open(page, '/');
    await expect(page.getByTestId('setup-wizard')).toHaveCount(0);
  });
});
