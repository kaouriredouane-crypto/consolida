import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { expect, test, type Page } from '@playwright/test';
import { ALL_SCREENS, open, settle } from './helpers';

/**
 * Accessibility audit (PLAN phase 9): axe-core (WCAG 2.1 A and AA rules)
 * on every screen of the application, light and dark theme, desktop and
 * mobile. Acceptance criterion: no violation of impact « serious » or
 * « critical ». axe-core is a test-only dependency (MPL-2.0), injected
 * from the local package, never shipped.
 */
const AXE = readFileSync(createRequire(import.meta.url).resolve('axe-core/axe.min.js'), 'utf8');

interface Violation {
  id: string;
  impact: string | null;
  help: string;
  nodes: { target: string[]; failureSummary?: string }[];
}

async function audit(page: Page): Promise<Violation[]> {
  await page.addScriptTag({ content: AXE });
  return page.evaluate(async () => {
    const axe = (
      window as unknown as { axe: { run: (c: unknown, o: unknown) => Promise<{ violations: Violation[] }> } }
    ).axe;
    const result = await axe.run(document, {
      runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'] },
      resultTypes: ['violations'],
    });
    return result.violations.map((v) => ({
      id: v.id,
      impact: v.impact,
      help: v.help,
      nodes: v.nodes.slice(0, 5).map((n) => ({ target: n.target, failureSummary: n.failureSummary })),
    }));
  });
}

function report(path: string, violations: Violation[]): string {
  return violations
    .map(
      (v) =>
        `${path} · ${v.impact} · ${v.id} — ${v.help}\n${v.nodes.map((n) => `    ${n.target.join(' ')}`).join('\n')}`,
    )
    .join('\n');
}

// « Éditorial » (default) on PC and mobile; the two other styles of DESIGN §2.6
// on PC only (same components, only the colour tokens differ).
const STYLES = ['editorial', 'instrument', 'swiss'] as const;

for (const style of STYLES)
  for (const theme of ['light', 'dark'] as const) {
    test.describe(`Accessibilité (axe-core), style ${style}, thème ${theme}`, () => {
      test.skip(({ browserName }) => browserName !== 'chromium');
      test.describe.configure({ timeout: 600_000 });

      test('no serious or critical violation on any screen', async ({ page }, info) => {
        test.skip(info.project.name === 'desktop-1280', 'covered by 1440 and 390');
        test.skip(style !== 'editorial' && info.project.name !== 'desktop-1440', 'colour tokens only');
        await page.addInitScript((s) => localStorage.setItem('consolida.style', s), style);
        const serious: string[] = [];
        const minor: string[] = [];
        for (const path of ALL_SCREENS) {
          await open(page, path, theme);
          await settle(page);
          const violations = await audit(page);
          const grave = violations.filter((v) => v.impact === 'serious' || v.impact === 'critical');
          if (grave.length) serious.push(report(path, grave));
          const rest = violations.filter((v) => !grave.includes(v));
          if (rest.length) minor.push(report(path, rest));
        }
        if (minor.length)
          await info.attach('axe-minor.txt', { body: minor.join('\n'), contentType: 'text/plain' });
        expect(serious, serious.join('\n')).toEqual([]);
      });

      test('no serious or critical violation on the access screens', async ({ page }, info) => {
        test.skip(info.project.name === 'desktop-1280', 'covered by 1440 and 390');
        test.skip(style !== 'editorial' && info.project.name !== 'desktop-1440', 'colour tokens only');
        await page.addInitScript((s) => localStorage.setItem('consolida.style', s), style);
        await open(page, '/', theme);
        const lock = page.getByTestId('topbar-lock');
        if (await lock.isVisible()) await lock.click();
        else {
          await page.getByTestId('user-menu').click();
          await page.getByTestId('menu-lock').click();
        }
        await expect(page.getByTestId('login-form')).toBeVisible();
        const serious: string[] = [];
        const check = async (name: string) => {
          const grave = (await audit(page)).filter((v) => v.impact === 'serious' || v.impact === 'critical');
          if (grave.length) serious.push(report(name, grave));
        };
        await check('login');
        await page.getByTestId('login-forgot').click();
        await page.getByTestId('recovery-key-input').fill('AAAA-BBBB-CCCC');
        await page.getByTestId('recovery-submit').click();
        await expect(page.getByTestId('recovery-error')).toBeVisible();
        await check('recovery');
        expect(serious, serious.join('\n')).toEqual([]);
      });
    });
  }
