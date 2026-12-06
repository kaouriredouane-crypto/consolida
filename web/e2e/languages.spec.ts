import { expect, test, type Page } from '@playwright/test';
import { ALL_SCREENS, open, settle } from './helpers';

/**
 * Languages (PLAN phase 9, v0.9.4).
 * 1. English: every screen, desktop and mobile — no horizontal scroll of the
 *    page and no label cut without an ellipsis (English labels are often
 *    longer or shorter than French ones).
 * 2. Right-to-left preparation for Arabic: the layout mirrors itself when the
 *    document direction is rtl (sidebar on the right, text aligned right),
 *    with captures for review.
 */

async function useEnglish(page: Page) {
  await page.addInitScript(() => localStorage.setItem('consolida.language', 'en'));
}

/** Labels whose text overflows their box without an ellipsis. */
async function clippedLabels(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const selector = 'main h1, main h2, main h3, button, a, label, th, [role="tab"], [role="radio"]';
    const out: string[] = [];
    for (const el of Array.from(document.querySelectorAll<HTMLElement>(selector))) {
      if (!el.offsetParent || !el.textContent?.trim() || el.getBoundingClientRect().width <= 2) continue;
      // Inside a scrollable table the cell is reachable by scrolling.
      if (el.closest('.scroll-region')) continue;
      const style = getComputedStyle(el);
      if (style.textOverflow === 'ellipsis') continue;
      // Visually hidden text (sr-only, e.g. the skip link) is not a label.
      if (style.clip !== 'auto' || style.clipPath !== 'none') continue;
      if (el.scrollWidth > el.clientWidth + 1 && style.overflowX !== 'visible') {
        out.push(`${el.tagName.toLowerCase()} « ${el.textContent.trim().slice(0, 60)} »`);
      }
    }
    return out;
  });
}

test.describe('English on every screen', () => {
  test.skip(({ browserName }) => browserName !== 'chromium');
  test.describe.configure({ timeout: 600_000 });

  test('no horizontal scroll and no clipped label', async ({ page }, info) => {
    test.skip(info.project.name === 'desktop-1280', 'covered by 1440 and 390');
    await useEnglish(page);
    const problems: string[] = [];
    for (const path of ALL_SCREENS) {
      await open(page, path);
      await settle(page);
      await expect(page.locator('html')).toHaveAttribute('lang', 'en');
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      if (overflow > 1) problems.push(`${path} · page scrolls horizontally by ${overflow}px`);
      for (const label of await clippedLabels(page)) problems.push(`${path} · clipped ${label}`);
    }
    expect(problems, problems.join('\n')).toEqual([]);
  });
});

test.describe('Right-to-left layout (Arabic preparation)', () => {
  test.skip(({ browserName }) => browserName !== 'chromium');

  for (const screen of [
    { name: '1-synthese', path: '/' },
    { name: '3-compte-de-resultat', path: '/pnl' },
  ]) {
    test(`${screen.name} mirrors itself`, async ({ page, isMobile }, info) => {
      await open(page, screen.path);
      await page.evaluate(() => document.documentElement.setAttribute('dir', 'rtl'));
      await settle(page);
      const width = page.viewportSize()?.width ?? 0;
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(overflow).toBeLessThanOrEqual(1);
      const box = async (selector: string) => {
        const b = await page.locator(selector).first().boundingBox();
        if (!b) throw new Error(`${selector} is not visible`);
        return b;
      };
      const h1 = await box('main h1');
      const main = await box('main');
      // The title starts on the right side of the content area.
      expect(Math.abs(h1.x + h1.width - (main.x + main.width))).toBeLessThan(64);
      if (!isMobile) expect((await box('aside')).x).toBeGreaterThan(width / 2);
      await page.screenshot({
        path: `e2e/__screenshots__/current/rtl-${screen.name}-${info.project.name}.png`,
      });
    });
  }
});
