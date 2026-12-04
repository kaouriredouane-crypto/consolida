import { describe, expect, it } from 'vitest';
import * as XLSX from 'xlsx';
import type { PedagogyExport } from '@/backend/generated/PedagogyExport';
import { exportFileName, plainCell, writeExport } from './write-export';

const tr = (k: string) => `[${k}]`;

describe('pedagogy export', () => {
  it('formats each unit without computing', () => {
    expect(plainCell({ t: 'MONEY', v: 123456 }, tr)).toEqual({ value: 1234.56, format: '#,##0.00' });
    expect(plainCell({ t: 'HOURS', v: 15_000 }, tr).value).toBe(1.5);
    expect(plainCell({ t: 'RATIO', v: 536_000 }, tr)).toEqual({ value: 0.536, format: '0.00%' });
    expect(plainCell({ t: 'LABEL', v: 'cols.cohort' }, tr).value).toBe('[pedagogy.export.cols.cohort]');
    expect(plainCell({ t: 'EMPTY' }, tr).value).toBeNull();
  });

  it('names the file after the source workbook', () => {
    expect(exportFileName('Budget Santé (v2).xlsx')).toBe('Budget_Santé_v2__export.xlsx');
  });

  it('writes values only, never formulas', async () => {
    const book: PedagogyExport = {
      kind: 'STATISTICAL',
      source: 'x.xlsx',
      sheets: [
        {
          key: 'summary',
          header: [
            { t: 'LABEL', v: 'cols.program' },
            { t: 'LABEL', v: 'cols.fullCost' },
          ],
          rows: [
            [
              { t: 'TEXT', v: "'=1+1" },
              { t: 'MONEY', v: 1_000_050 },
            ],
          ],
        },
      ],
    };
    const wb = XLSX.read(await writeExport(book, tr), { type: 'array' });
    const ws = wb.Sheets[wb.SheetNames[0] ?? ''];
    expect(ws?.['A2']?.v).toBe("'=1+1");
    expect(ws?.['A2']?.f).toBeUndefined();
    expect(ws?.['B2']?.v).toBe(10000.5);
  });
});
