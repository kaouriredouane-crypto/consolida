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
      bg: '#f7f8fa',
      surface: '#ffffff',
      text: '#0b1220',
      accent: '#1f4fd8',
      positive: '#0e8a5f',
      negative: '#c2362b',
    });
  });

  it('matches the validated dark palette', () => {
    expect(dark).toMatchObject({ bg: '#0a0d14', surface: '#11151f', text: '#e7eaf0', positive: '#34c38f' });
  });

  it.each([
    ['light', light],
    ['dark', dark],
  ])('meets WCAG AA contrast in the %s theme', (_, t) => {
    for (const fg of ['text', 'text-2', 'accent', 'negative']) {
      expect(contrast(t[fg] ?? '', t.surface ?? ''), fg).toBeGreaterThanOrEqual(4.5);
    }
    // --positive (#0E8A5F) reaches 4.36:1: charts, icons and large figures
    // only (3:1). Small text uses --positive-text (owner decision 30/11).
    expect(contrast(t.positive ?? '', t.surface ?? '')).toBeGreaterThanOrEqual(3);
    for (const fg of ['positive-text', 'warning-text']) {
      expect(contrast(t[fg] ?? '', t.surface ?? ''), fg).toBeGreaterThanOrEqual(4.5);
      expect(contrast(t[fg] ?? '', t.bg ?? ''), `${fg} on bg`).toBeGreaterThanOrEqual(4.5);
    }
    expect(contrast(t['accent-contrast'] ?? '', t.accent ?? '')).toBeGreaterThanOrEqual(4.5);
  });
});
