import { expect, test } from '@playwright/test';
import { open, signInAs } from './helpers';

/** Phase 1: project creation, login, roles and scopes, audit log. */
test.describe('Projet chiffré et sécurité', () => {
  test.skip(({ isMobile }) => isMobile, 'desktop flows');

  test('creates a project with a recovery key shown once', async ({ page }) => {
    test.setTimeout(90_000);
    await page.goto('/');
    await page.getByTestId('welcome-create').click();
    await page.getByTestId('create-holding').fill('Holding Test');
    await page.getByTestId('create-next').click();
    await page.getByTestId('create-name').fill('Admin Test');
    await page.getByTestId('create-password').fill('court');
    await expect(page.getByTestId('password-strength')).toContainText('12 caractères');
    await page.getByTestId('create-password').fill('Budget-Atlas-2027!');
    await page.getByTestId('create-confirm').fill('Budget-Atlas-2027!');
    await page.getByTestId('create-submit').click();
    const key = page.getByTestId('recovery-key');
    await expect(key).toBeVisible({ timeout: 60_000 });
    expect((await key.innerText()).split(/\s+/).filter(Boolean)).toHaveLength(13);
    await expect(page.getByTestId('create-finish')).toBeDisabled();
    await page.getByTestId('recovery-kept').check();
    await page.getByTestId('create-finish').click();
    // A new project opens the first-setup assistant (EX-F04), which can be skipped.
    await page.getByTestId('setup-skip-all').click();
    await expect(page.getByTestId('setup-wizard')).toHaveCount(0);
    await expect(page.locator('main h1')).toHaveText('Synthèse pour la direction');
    // A new project has no amounts yet: an illustrated empty state, no demo figures.
    await expect(page.getByTestId('dashboard-empty')).toBeVisible();
    await expect(page.getByTestId('demo-data-banner')).toHaveCount(0);
  });

  test('a forgotten administrator login is found with the recovery key', async ({ page }) => {
    test.setTimeout(120_000);
    await page.goto('/');
    await page.getByTestId('welcome-create').click();
    await page.getByTestId('create-holding').fill('Holding Test');
    await page.getByTestId('create-next').click();
    await page.getByTestId('create-login').fill('dg.holding');
    await page.getByTestId('create-name').fill('Directeur général');
    await page.getByTestId('create-password').fill('Budget-Atlas-2027!');
    await page.getByTestId('create-confirm').fill('Budget-Atlas-2027!');
    await page.getByTestId('create-submit').click();
    const shown = page.getByTestId('recovery-key');
    await expect(shown).toBeVisible({ timeout: 60_000 });
    const key = (await shown.innerText()).split(/\s+/).filter(Boolean).join('-');
    await page.getByTestId('recovery-kept').check();
    await page.getByTestId('create-finish').click();
    await page.getByTestId('setup-skip-all').click();
    await page.getByTestId('topbar-lock').click();

    await page.getByTestId('login-forgot').click();
    const submit = page.getByTestId('recovery-submit');
    // A wrong key shows nothing and imposes the same delay as a password.
    await page.getByTestId('recovery-key-input').fill('AAAA-BBBB-CCCC');
    await submit.click();
    await expect(page.getByTestId('recovery-error')).toBeVisible();
    await expect(page.getByTestId('recovery-admins')).toHaveCount(0);
    await page.getByTestId('recovery-key-input').fill(key.toLowerCase());
    await expect(submit).toBeEnabled({ timeout: 15_000 });
    await submit.click();
    // The only administrator is listed with its login, and preselected.
    const admins = page.getByTestId('recovery-admins');
    await expect(admins).toContainText('dg.holding');
    await expect(admins).toContainText('Directeur général');
    await expect(admins.getByRole('radio')).toBeChecked();
    await page.getByTestId('recovery-password').fill('Nouveau-Mot-De-Passe-2027');
    await submit.click();
    await expect(page.locator('main h1')).toHaveText('Synthèse pour la direction', { timeout: 30_000 });

    // The new password opens the project with the login found.
    await page.getByTestId('topbar-lock').click();
    await page.getByTestId('login-user').fill('dg.holding');
    await page.getByTestId('login-password').fill('Nouveau-Mot-De-Passe-2027');
    await page.getByTestId('login-submit').click();
    await expect(page.locator('main h1')).toHaveText('Synthèse pour la direction', { timeout: 30_000 });
  });

  test('wrong passwords impose a growing delay', async ({ page }) => {
    await open(page, '/');
    await page.getByTestId('topbar-lock').click();
    await page.getByTestId('login-user').fill('admin');
    await page.getByTestId('login-password').fill('mauvais-mot-de-passe');
    await page.getByTestId('login-submit').click();
    await expect(page.getByTestId('login-error')).toContainText('réessayez dans');
    await expect(page.getByTestId('login-submit')).toBeDisabled();
  });

  test('an entity controller sees only its scope', async ({ page }) => {
    await open(page, '/');
    await signInAs(page, 'ctrl.ua');
    await page.goto('/#/structure');
    const tree = page.getByTestId('structure-tree');
    await expect(tree).toContainText('Université Atlas');
    await expect(tree).not.toContainText('Clinique');
    await expect(page.getByTestId('structure-readonly')).toBeVisible();
    await expect(page.getByTestId('entity-add')).toHaveCount(0);
    // Administration is hidden, not just disabled.
    await expect(page.getByRole('link', { name: 'Utilisateurs' })).toHaveCount(0);
  });

  test('management can read but never modify', async ({ page }) => {
    await open(page, '/');
    await signInAs(page, 'direction');
    await page.goto('/#/structure');
    await expect(page.getByTestId('structure-tree')).toContainText('Clinique Atlas Anfa');
    await expect(page.getByTestId('entity-edit')).toHaveCount(0);
    await expect(page.getByTestId('bu-add')).toHaveCount(0);
    await expect(page.getByRole('link', { name: "Journal d'audit" })).toHaveCount(0);
  });

  test('administrator manages users; the audit log stays intact', async ({ page }) => {
    await open(page, '/admin/users');
    await page.goto('/#/admin/users');
    await expect(page.getByTestId('users-table').locator('tbody tr')).toHaveCount(5);
    await page.getByTestId('user-add').click();
    await page.getByTestId('user-login').fill('ctrl.clinique');
    await page.getByTestId('user-name').fill('Contrôleur Clinique');
    await page
      .getByTestId('scope-picker')
      .getByLabel(/Clinique Atlas Anfa/)
      .check();
    await page.getByTestId('user-save').click();
    await expect(page.getByTestId('users-table').locator('tbody tr')).toHaveCount(6);
    await page.goto('/#/admin/audit');
    await expect(page.getByTestId('audit-table')).toContainText('Création d');
    await page.getByTestId('audit-verify').click();
    await expect(page.getByTestId('audit-result')).toContainText('Journal intact');
  });

  test('structure edits are validated and journaled', async ({ page }) => {
    await open(page, '/structure');
    await page.goto('/#/structure');
    await page.getByTestId('entity-add').click();
    await page.getByTestId('form-code').fill('X Y');
    await page.getByTestId('form-name').fill('Nouvelle école');
    await page.getByTestId('form-save').click();
    await expect(page.getByTestId('form-error')).toContainText('Code invalide');
    await page.getByTestId('form-code').fill('NE');
    await page.getByTestId('form-save').click();
    await expect(page.getByTestId('structure-tree')).toContainText('Nouvelle école');
  });

  test('editing an entity starts from its saved values', async ({ page }) => {
    await open(page, '/structure');
    await page.goto('/#/structure');
    const card = page.getByTestId('entity-card');
    const code = (await card.locator('dd').first().textContent())?.trim() ?? '';
    expect(code).not.toBe('');
    await page.getByTestId('entity-edit').click();
    await expect(page.getByTestId('form-code')).toHaveValue(code);
    await expect(page.getByTestId('form-name')).not.toHaveValue('');
    await page.getByTestId('form-fy-start').selectOption('4');
    await page.getByTestId('form-save').click();
    await expect(page.getByTestId('structure-form')).toBeHidden();
    await expect(card).toContainText('Avril');
    await page.getByTestId('entity-edit').click();
    await expect(page.getByTestId('form-fy-start')).toHaveValue('4');
  });

  test('Object.prototype is frozen, as in the desktop shell', async ({ page }) => {
    await open(page, '/');
    expect(await page.evaluate(() => Object.isFrozen(Object.prototype))).toBe(true);
  });

  test('backups are a desktop feature', async ({ page }) => {
    await open(page, '/');
    await page.goto('/#/admin/backups');
    await expect(page.getByTestId('backups-desktop-only')).toBeVisible();
  });
});
