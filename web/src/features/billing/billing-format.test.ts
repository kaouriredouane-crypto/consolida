import { describe, expect, it } from 'vitest';
import type { DocumentRow } from '@/backend/generated/DocumentRow';
import { docState } from './format';
import { newLine, parseLine } from './lines-editor';

const row = (
  status: 'DRAFT' | 'ISSUED',
  kind: 'INVOICE' | 'CREDIT_NOTE',
  open: number | null,
): DocumentRow => ({
  document: {
    entity: 'UA',
    id: 'D1',
    kind,
    status,
    number: status === 'ISSUED' ? 'FA-2027-00001' : null,
    date: '2027-01-05',
    due: '2027-02-04',
    customer: 'B01',
    lines: [],
    origin: null,
    exemption: '',
    note: '',
  },
  totals: { lines: [], rates: [], base: 100_000, vat: 20_000, total: 120_000 },
  open,
  entry: [],
});

describe('billing', () => {
  it('reads the state of a document from what the core left open', () => {
    expect(docState(row('DRAFT', 'INVOICE', null))).toBe('draft');
    expect(docState(row('ISSUED', 'INVOICE', 120_000))).toBe('open');
    expect(docState(row('ISSUED', 'INVOICE', 20_000))).toBe('partial');
    expect(docState(row('ISSUED', 'INVOICE', 0))).toBe('settled');
    expect(docState(row('ISSUED', 'CREDIT_NOTE', null))).toBe('credit');
  });

  it('parses a typed line into the integer units of the core', () => {
    const line = { ...newLine(2000), label: 'Formation', qty: '2,5', unit: '1 200,50', discount: '10' };
    expect(parseLine(line)).toEqual({
      label: 'Formation',
      qtyMilli: 2500,
      unitCents: 120_050,
      discountBps: 1000,
      vatBps: 2000,
      account: '7124',
    });
    expect(parseLine({ ...line, qty: '1,2345' })).toBeNull();
    expect(parseLine({ ...line, label: ' ' })).toBeNull();
    expect(parseLine({ ...line, unit: 'abc' })).toBeNull();
  });
});
