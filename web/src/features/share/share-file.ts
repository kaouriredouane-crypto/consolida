/**
 * Share file (PRD §12, channel 3): the single-file viewer with the sealed
 * snapshot embedded. The envelope is base64url text (no `<`, `&` or quote),
 * so it can be placed in the HTML as is.
 */
const SLOT = '<script id="consolida-share" type="application/x-consolida-share"></script>';

export function shareHtml(template: string, envelope: string, lang: 'fr' | 'en'): string {
  if (!/^CSHARE1\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+$/.test(envelope)) throw new Error('share.errors.seal');
  if (!template.includes(SLOT)) throw new Error('share.errors.viewer');
  return template
    .replace(
      SLOT,
      () => `<script id="consolida-share" type="application/x-consolida-share">${envelope}</script>`,
    )
    .replace('<html lang="fr">', () => `<html lang="${lang}">`);
}

/** `consolida-partage-<title>-<date>.html`, with plain characters only. */
export function shareFileName(title: string, generatedAt: string): string {
  const slug = title
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '')
    .slice(0, 48);
  return `consolida-partage-${slug || 'vue'}-${generatedAt.slice(0, 10)}.html`;
}

/** Expiry choices (EX-S03): one hour, one day, seven days or a date. */
export type ExpiryChoice = '1h' | '24h' | '7d' | 'date';

const HOUR = 3_600_000;

/** Expiry in milliseconds; a date ends at 23:59 local time that day. */
export function expiryMs(choice: ExpiryChoice, now: number, date: string): number | null {
  if (choice === '1h') return now + HOUR;
  if (choice === '24h') return now + 24 * HOUR;
  if (choice === '7d') return now + 7 * 24 * HOUR;
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);
  if (!m) return null;
  const end = new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]), 23, 59, 0, 0).getTime();
  return Number.isFinite(end) && end > now ? end : null;
}
