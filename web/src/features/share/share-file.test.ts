import { describe, expect, it } from 'vitest';
import { expiryMs, shareFileName, shareHtml } from './share-file';

const TEMPLATE =
  '<!doctype html><html lang="fr"><body><script id="consolida-share" type="application/x-consolida-share"></script></body></html>';

describe('share file', () => {
  it('embeds the envelope and the language in the viewer', () => {
    const html = shareHtml(TEMPLATE, 'CSHARE1.abc_-.DEF', 'en');
    expect(html).toContain('<html lang="en">');
    expect(html).toContain('application/x-consolida-share">CSHARE1.abc_-.DEF</script>');
  });

  it('refuses anything but an envelope, and a template without its slot', () => {
    expect(() => shareHtml(TEMPLATE, 'CSHARE1.a.b</script><script>', 'fr')).toThrow();
    expect(() => shareHtml('<html lang="fr"></html>', 'CSHARE1.a.b', 'fr')).toThrow();
  });

  it('names the file with plain characters', () => {
    expect(shareFileName('Synthèse — COMEX / décembre', '2026-12-06T10:00:00Z')).toBe(
      'consolida-partage-synthese-comex-decembre-2026-12-06.html',
    );
  });

  it('computes the expiry choices', () => {
    const now = new Date(2026, 11, 6, 10, 0).getTime();
    expect(expiryMs('1h', now, '')).toBe(now + 3_600_000);
    expect(expiryMs('7d', now, '')).toBe(now + 7 * 86_400_000);
    expect(expiryMs('date', now, '2026-12-31')).toBe(new Date(2026, 11, 31, 23, 59).getTime());
    expect(expiryMs('date', now, '2026-12-01')).toBeNull();
    expect(expiryMs('date', now, '')).toBeNull();
  });
});
