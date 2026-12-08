import { describe, expect, it } from 'vitest';
import {
  formatAmount,
  formatBps,
  formatTenths,
  formatTimes,
  formatCents,
  formatCompact,
  formatHours,
  formatInteger,
  formatPoints,
  formatSignedCompact,
  formatUnits,
  THIN_SPACE,
} from './format';

const s = THIN_SPACE;
const n = ' ';
const m = '−';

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
    expect(formatCents(123456, { decimals: false })).toBe(`1${s}235`);
  });
  it('refuses unsafe numbers', () => {
    expect(formatCents(0.5)).toBe('n.d.');
    expect(formatCents(Number.MAX_SAFE_INTEGER + 2)).toBe('n.d.');
  });
});

describe('units and abbreviations (DESIGN §4)', () => {
  it('formats table amounts in MAD, k MAD and M MAD', () => {
    expect(formatAmount(3_069_000_000, 'MMAD')).toBe('30,7');
    expect(formatAmount(41_249_900, 'kMAD')).toBe('412');
    expect(formatAmount(-125_000_000, 'MAD')).toBe(`(1${s}250${s}000)`);
  });
  it('abbreviates compact amounts', () => {
    expect(formatCompact(3_069_000_000)).toBe(`30,7${n}M${n}MAD`);
    expect(formatCompact(41_249_900)).toBe(`412${n}k${n}MAD`);
    expect(formatCompact(95_000)).toBe(`950${n}MAD`);
    expect(formatCompact(21_399_643_700)).toBe(`214,0${n}M${n}MAD`);
    expect(formatCompact(250_000_000_000)).toBe(`2,5${n}Md${n}MAD`);
    expect(formatCompact(-41_249_900)).toBe(`(412${n}k${n}MAD)`);
    expect(formatSignedCompact(-82_680_170)).toBe(`${m}827${n}k${n}MAD`);
    expect(formatUnits(40_977)).toBe(`40${s}977${n}MAD`);
  });
  it('formats percentages, points, hours and integers', () => {
    expect(formatBps(420)).toBe(`4,2${n}%`);
    expect(formatBps(-156, { signed: true })).toBe(`${m}1,6${n}%`);
    expect(formatBps(111, { signed: true })).toBe(`+1,1${n}%`);
    expect(formatBps(null)).toBe('n.d.');
    expect(formatPoints(-640)).toBe(`${m}6,4${n}pts`);
    expect(formatHours(1_213_200)).toBe(`12${s}132${n}h`);
    expect(formatInteger(120, { signed: true })).toBe('+120');
  });
});

describe('formatTimes', () => {
  it('shows a multiple with two decimals and an optional sign', () => {
    expect(formatTimes(13_333)).toBe('1,33\u00a0×');
    expect(formatTimes(-1_250, { signed: true })).toBe('−0,13\u00a0×');
    expect(formatTimes(1_250, { signed: true })).toBe('+0,13\u00a0×');
    expect(formatTimes(null)).toBe('n.d.');
  });
});

describe('formatTenths', () => {
  it('shows tenths with one decimal and a sign on demand', () => {
    expect(formatTenths(624)).toBe('62,4');
    expect(formatTenths(-15)).toBe('−1,5');
    expect(formatTenths(15, { signed: true })).toBe('+1,5');
    expect(formatTenths(0, { signed: true })).toBe('0,0');
    expect(formatTenths(null)).toBe('n.d.');
  });
});
