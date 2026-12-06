import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';
import { expect, test, type Browser, type BrowserContext, type Page } from '@playwright/test';

/**
 * Share on the local network (PRD §12, channel 1), with the real share
 * server (`consolida-share-server`, example `lan_fixture`) and a real
 * browser: the key never reaches the server, nothing is served without
 * the PIN, 5 wrong PINs block the share, a revoked or expired link answers
 * « Lien expiré ».
 */
const DIR = 'e2e/__screenshots__/current';
const ROOT = fileURLToPath(new URL('../..', import.meta.url));
const VIEWER = fileURLToPath(new URL('../../viewer/dist/index.html', import.meta.url));
const SNAPSHOT = fileURLToPath(new URL('./fixtures/share-snapshot.json', import.meta.url));

interface Served {
  url: string;
  pin: string;
  key: string;
  process: ChildProcessWithoutNullStreams;
  send: (command: 'revoke' | 'expire') => void;
}

/** Starts one share on 127.0.0.1 and reads its link and PIN. */
async function serve(): Promise<Served> {
  const child = spawn(
    'cargo',
    ['run', '-q', '-p', 'consolida-share-server', '--example', 'lan_fixture', '--', VIEWER, SNAPSHOT],
    { cwd: ROOT },
  );
  const first = await new Promise<string>((resolve, reject) => {
    const lines = createInterface({ input: child.stdout });
    lines.once('line', resolve);
    child.once('exit', (code) => reject(new Error(`lan_fixture exited (${code})`)));
  });
  const { url, pin } = JSON.parse(first) as { url: string; pin: string };
  return {
    url,
    pin,
    key: new URL(url).hash.slice('#k='.length),
    process: child,
    send: (command) => child.stdin.write(`${command}\n`),
  };
}

interface Reader {
  context: BrowserContext;
  page: Page;
  /** Every request and its body, as the server could see them. */
  sent: string[];
}

async function reader(browser: Browser, opts: { mobile?: boolean; dark?: boolean } = {}): Promise<Reader> {
  const context = await browser.newContext({
    locale: 'fr-FR',
    colorScheme: opts.dark ? 'dark' : 'light',
    viewport: opts.mobile ? { width: 390, height: 844 } : { width: 1440, height: 900 },
    deviceScaleFactor: opts.mobile ? 2 : 1,
    isMobile: !!opts.mobile,
    hasTouch: !!opts.mobile,
  });
  const sent: string[] = [];
  context.on('request', (r) => sent.push(`${r.method()} ${r.url()} ${r.postData() ?? ''}`));
  return { context, page: await context.newPage(), sent };
}

async function typePin(page: Page, pin: string) {
  await page.getByTestId('viewer-pin').fill(pin);
  await page.getByTestId('viewer-open').click();
}

const wrong = (pin: string) => (pin === '000000' ? '000001' : '000000');

test.describe('Partage par le Wi-Fi local (PRD §12)', () => {
  test.skip(({ isMobile }) => isMobile, 'one browser drives every device size');
  test.describe.configure({ timeout: 600_000 });

  let served: Served;
  test.beforeEach(async () => {
    served = await serve();
  });
  test.afterEach(() => {
    served.process.kill();
  });

  test('the PIN opens the share; the key never reaches the server', async ({ browser }) => {
    const desktop = await reader(browser);
    const response = await desktop.page.goto(served.url);
    expect(response?.status()).toBe(200);
    expect(response?.headers()['content-security-policy']).toContain("connect-src 'self'");
    await expect(desktop.page.getByTestId('viewer-lock')).toBeVisible();
    await expect(desktop.page.getByTestId('viewer-lock')).toContainText('PIN');

    await typePin(desktop.page, wrong(served.pin));
    await expect(desktop.page.getByTestId('viewer-error')).toContainText('4');
    await expect(desktop.page.getByTestId('viewer-tab')).toHaveCount(0);

    await typePin(desktop.page, served.pin);
    await expect(desktop.page.getByTestId('viewer-tab')).toHaveCount(2);
    await expect(desktop.page.locator('body')).toContainText('Groupe Atlas');
    await desktop.page.screenshot({ path: `${DIR}/13-partage-wifi-desktop-1440-light.png` });
    for (const line of desktop.sent) expect(line).not.toContain(served.key);
    expect(desktop.sent.some((l) => l.startsWith('POST') && l.includes('/open'))).toBe(true);
    await desktop.context.close();

    for (const dark of [false, true]) {
      const phone = await reader(browser, { mobile: true, dark });
      await phone.page.goto(served.url);
      const theme = dark ? 'dark' : 'light';
      await phone.page.screenshot({ path: `${DIR}/13-partage-wifi-pin-mobile-390-${theme}.png` });
      await typePin(phone.page, served.pin);
      await expect(phone.page.getByTestId('viewer-tab')).toHaveCount(2);
      const width = await phone.page.evaluate(() => document.documentElement.scrollWidth);
      expect(width).toBeLessThanOrEqual(390);
      await phone.page.screenshot({ path: `${DIR}/13-partage-wifi-mobile-390-${theme}.png` });
      for (const line of phone.sent) expect(line).not.toContain(served.key);
      await phone.context.close();
    }
  });

  test('without the PIN nothing is served; 5 wrong PINs block the share', async ({ browser, request }) => {
    const base = served.url.split('#')[0] ?? '';
    const page = await request.get(base);
    // The viewer only: no envelope (`CSHARE1.` then a base64url JSON header).
    expect(await page.text()).not.toContain('CSHARE1.eyJ');
    const noPin = await request.post(`${base}/open`, { data: {} });
    expect(noPin.status()).toBe(400);

    const r = await reader(browser, { mobile: true });
    await r.page.goto(served.url);
    for (let left = 4; left >= 1; left--) {
      await typePin(r.page, wrong(served.pin));
      await expect(r.page.getByTestId('viewer-error')).toContainText(String(left));
    }
    await typePin(r.page, wrong(served.pin));
    await expect(r.page.getByTestId('viewer-blocked')).toBeVisible();
    await r.page.screenshot({ path: `${DIR}/13-partage-wifi-bloque-mobile-390-light.png` });
    // The right PIN is refused as well, from another device.
    const right = await request.post(`${base}/open`, { data: { pin: served.pin } });
    expect(right.status()).toBe(423);
    expect(await right.text()).not.toContain('CSHARE1.eyJ');
    await r.page.reload();
    await expect(r.page.getByTestId('viewer-blocked')).toBeVisible();
    await r.context.close();
  });

  test('a revoked share closes at once; an expired link answers « Lien expiré »', async ({ browser }) => {
    const r = await reader(browser);
    await r.page.clock.install();
    await r.page.goto(served.url);
    await typePin(r.page, served.pin);
    await expect(r.page.getByTestId('viewer-tab')).toHaveCount(2);

    served.send('revoke');
    await r.page.clock.runFor(11_000);
    await expect(r.page.getByTestId('viewer-expired')).toBeVisible();
    await expect(r.page.getByTestId('viewer-tab')).toHaveCount(0);
    const again = await r.page.reload();
    expect(again?.status()).toBe(410);
    await expect(r.page.locator('h1').first()).toHaveText('Lien expiré');
    await r.context.close();
  });

  test('an expired share answers « Lien expiré »', async ({ browser }) => {
    served.send('expire');
    const r = await reader(browser, { mobile: true });
    await expect.poll(async () => (await r.page.goto(served.url))?.status(), { timeout: 10_000 }).toBe(410);
    await expect(r.page.locator('h1').first()).toHaveText('Lien expiré');
    await r.page.screenshot({ path: `${DIR}/13-partage-wifi-expire-mobile-390-light.png` });
    await r.context.close();
  });
});
