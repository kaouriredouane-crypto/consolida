import { describe, expect, it } from 'vitest';
import { parseMoney, parsePercent, scaledToText } from './parse-input';

describe('parse-input', () => {
  it('reads amounts exactly, in cents', () => {
    expect(parseMoney('50 000')).toBe(5_000_000);
    expect(parseMoney('0,1')).toBe(10);
    expect(parseMoney('1234.56')).toBe(123_456);
    expect(parseMoney(',5')).toBe(50);
    expect(parseMoney('1 000')).toBe(100_000);
  });

  it('refuses what is not an amount', () => {
    for (const bad of ['', 'abc', '1,234', '1e3', '-5', '1,2,3', ',']) {
      expect(parseMoney(bad), bad).toBeNull();
    }
    expect(parseMoney('12,')).toBe(1200);
    expect(parseMoney('99999999999999999999')).toBeNull();
  });

  it('reads percentages in basis points', () => {
    expect(parsePercent('5')).toBe(500);
    expect(parsePercent('2,5')).toBe(250);
    expect(parsePercent('100')).toBe(10_000);
    expect(parsePercent('0,05')).toBe(5);
  });

  it('shows integer units back as text', () => {
    expect(scaledToText(500)).toBe('5');
    expect(scaledToText(250)).toBe('2,5');
    expect(scaledToText(5)).toBe('0,05');
    expect(scaledToText(5_000_000)).toBe('50000');
    expect(scaledToText(0)).toBe('0');
  });
});
