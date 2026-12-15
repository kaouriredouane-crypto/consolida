import { describe, expect, it } from 'vitest';
import { cellText } from './grid';
import { footerText, xmlSafe } from './package';

describe('text written in a workbook', () => {
  it('drops what XML 1.0 forbids and keeps the rest', () => {
    expect(xmlSafe('a\u0001b\u000bc\td\ne￾f\uD800g😀')).toBe('abc\td\nefg😀');
  });

  it('neutralises formulas and cuts a cell to the Excel limit', () => {
    expect(cellText('=1+1')).toBe("'=1+1");
    const long = cellText('x'.repeat(40_000));
    expect(long).toHaveLength(32_767);
    expect(long.endsWith('…')).toBe(true);
  });

  it('keeps a footer section short, on one line, with literal ampersands', () => {
    expect(footerText('Atlas & Cie')).toBe('Atlas && Cie');
    expect(footerText('a\n  b')).toBe('a b');
    const long = footerText('n'.repeat(300));
    expect(long).toHaveLength(60);
  });
});
