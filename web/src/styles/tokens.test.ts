import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const css = readFileSync(fileURLToPath(new URL('./tokens.css', import.meta.url)), 'utf8');

function block(selector: string): Record<string, string> {
  const start = css.indexOf(selector);
  const body = css.slice(css.indexOf('{', start) + 1, css.indexOf('}', start));
  return Object.fromEntries([...body.matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2]?.trim()]));
}

function luminance(hex: string): number {
  const channels = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
  const [r, g, b] = channels.map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * (r ?? 0) + 0.7152 * (g ?? 0) + 0.0722 * (b ?? 0);
}

function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return ((hi ?? 0) + 0.05) / ((lo ?? 0) + 0.05);
}

describe('design tokens (DESIGN §2)', () => {
  const light = block("[data-theme='light']");
  const dark = block("[data-theme='dark']");

  it('matches the validated light palette', () => {
    expect(light).toMatchObject({
      bg: '#f4efe5',
      surface: '#faf7f0',
      text: '#18160f',
      accent: '#1f3a5c',
      kicker: '#7a2e1f',
      positive: '#2e6a3e',
      negative: '#a8321d',
    });
  });

  it('matches the validated dark palette', () => {
    expect(dark).toMatchObject({ bg: '#16140f', surface: '#1c1913', text: '#efe8db', positive: '#86c095' });
  });

  it.each([
    ['light', light],
    ['dark', dark],
  ])('meets WCAG AA contrast in the %s theme', (_, t) => {
    for (const fg of ['text', 'text-2', 'text-3', 'accent', 'kicker', 'negative']) {
      expect(contrast(t[fg] ?? '', t.surface ?? ''), fg).toBeGreaterThanOrEqual(4.5);
    }
    // --positive must reach 3:1 (charts, icons, large figures); small text
    // uses --positive-text (owner decision 30/11), which must reach 4.5:1.
    expect(contrast(t.positive ?? '', t.surface ?? '')).toBeGreaterThanOrEqual(3);
    for (const fg of ['text', 'text-2', 'text-3', 'negative']) {
      expect(contrast(t[fg] ?? '', t.bg ?? ''), `${fg} on bg`).toBeGreaterThanOrEqual(4.5);
    }
    for (const fg of ['positive-text', 'warning-text']) {
      expect(contrast(t[fg] ?? '', t.surface ?? ''), fg).toBeGreaterThanOrEqual(4.5);
      expect(contrast(t[fg] ?? '', t.bg ?? ''), `${fg} on bg`).toBeGreaterThanOrEqual(4.5);
    }
    expect(contrast(t['accent-contrast'] ?? '', t.accent ?? '')).toBeGreaterThanOrEqual(4.5);
  });

  describe.each([
    ['instrument', 'light'],
    ['instrument', 'dark'],
    ['swiss', 'light'],
    ['swiss', 'dark'],
  ])('style %s, %s theme (DESIGN §2.6)', (style, theme) => {
    const t = {
      ...(theme === 'light' ? light : dark),
      ...block(`[data-style='${style}'][data-theme='${theme}']`),
    };
    it('meets WCAG AA contrast', () => {
      for (const fg of ['text', 'text-2', 'text-3', 'kicker', 'negative', 'positive-text', 'warning-text']) {
        expect(contrast(t[fg] ?? '', t.surface ?? ''), fg).toBeGreaterThanOrEqual(4.5);
        expect(contrast(t[fg] ?? '', t.bg ?? ''), `${fg} on bg`).toBeGreaterThanOrEqual(4.5);
      }
      expect(contrast(t['accent-contrast'] ?? '', t.accent ?? ''), 'accent-contrast').toBeGreaterThanOrEqual(
        4.5,
      );
      expect(contrast(t['nav-active-text'] ?? '', t['nav-active-bg'] ?? ''), 'nav').toBeGreaterThanOrEqual(
        4.5,
      );
      if (style === 'swiss') {
        expect(contrast(t['hero-text'] ?? '', t['hero-bg'] ?? ''), 'hero').toBeGreaterThanOrEqual(4.5);
      } else {
        expect(contrast('#121312', t.mark ?? ''), 'kicker on mark').toBeGreaterThanOrEqual(4.5);
      }
    });
  });
});
