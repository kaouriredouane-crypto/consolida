import { describe, expect, it } from 'vitest';
import { formatCents, THIN_SPACE } from './format';

const s = THIN_SPACE;

describe('formatCents', () => {
  it('groups thousands with a narrow no-break space and uses a decimal comma', () => {
    expect(formatCents(123456789)).toBe(`1${s}234${s}567,89`);
    expect(formatCents(100_000_000)).toBe(`1${s}000${s}000,00`);
  });

  it('puts negatives in parentheses', () => {
    expect(formatCents(-125_000_000)).toBe(`(1${s}250${s}000,00)`);
  });

  it('handles small values and omitted decimals', () => {
    expect(formatCents(5)).toBe('0,05');
    expect(formatCents(0)).toBe('0,00');
    expect(formatCents(123456, { decimals: false })).toBe(`1${s}234`);
  });

  it('refuses unsafe numbers', () => {
    expect(formatCents(0.5)).toBe('n.d.');
    expect(formatCents(Number.MAX_SAFE_INTEGER + 2)).toBe('n.d.');
  });
});
