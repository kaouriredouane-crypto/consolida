import { describe, expect, it } from 'vitest';
import { contrastRatio, deriveAccent, parseHex } from './color';

const WHITE: [number, number, number] = [0xfa, 0xf7, 0xf0]; // paper surface
const DARK: [number, number, number] = [0x1c, 0x19, 0x13];

describe('accent derived from the holding colour', () => {
  it.each(['#1F4FD8', '#FFD400', '#00A86B', '#8B0000', '#C8A2C8', '#000000', '#FFFFFF'])(
    'guarantees AA contrast in both themes for %s',
    (hex) => {
      const derived = deriveAccent(hex);
      expect(derived).not.toBeNull();
      const light = parseHex(derived?.light.accent ?? '');
      const dark = parseHex(derived?.dark.accent ?? '');
      expect(light && contrastRatio(light, WHITE)).toBeGreaterThanOrEqual(4.5);
      expect(dark && contrastRatio(dark, DARK)).toBeGreaterThanOrEqual(4.5);
      const lightText = parseHex(derived?.light.contrast ?? '');
      expect(light && lightText && contrastRatio(lightText, light)).toBeGreaterThanOrEqual(4.5);
    },
  );

  it('keeps an already compliant colour unchanged in the light theme', () => {
    expect(deriveAccent('#1F4FD8')?.light.accent).toBe('#1f4fd8');
  });

  it('rejects invalid input', () => {
    expect(deriveAccent('blue')).toBeNull();
  });
});
