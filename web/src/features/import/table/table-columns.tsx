import type { TableConfig } from '@/backend/generated/TableConfig';
import type { TableField } from '@/backend/generated/TableField';
import type { TableKind } from '@/backend/generated/TableKind';
import { Field, Input, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { columnName } from '../wizard/config';

/** Fields of each kind of reference table, in the order of the core. */
export const TABLE_FIELDS: Record<TableKind, TableField[]> = {
  RATES: ['FROM', 'RATE', 'PERIOD', 'TO', 'RATE_TYPE'],
  ENTITIES: ['CODE', 'NAME', 'SECTOR', 'CURRENCY', 'FY_START', 'OWNERSHIP'],
  BUS: ['CODE', 'NAME', 'ENTITY', 'BUDGET_TYPE', 'ROLE', 'OWNER'],
  ASSETS: [
    'ENTITY',
    'CODE',
    'NAME',
    'ACCOUNT',
    'IN_SERVICE',
    'COST',
    'LIFE',
    'METHOD',
    'DISPOSAL_DATE',
    'DISPOSAL_PRICE',
  ],
  INVESTMENTS: [
    'VERSION',
    'ENTITY',
    'CODE',
    'NAME',
    'ACCOUNT',
    'IN_SERVICE',
    'COST',
    'LIFE',
    'METHOD',
    'VAT',
    'SCHEDULE',
  ],
  RECEIVABLES: [
    'ENTITY',
    'CUSTOMER',
    'NAME',
    'PIECE',
    'DOC_DATE',
    'DUE',
    'AMOUNT',
    'DEBIT',
    'CREDIT',
    'LETTER',
  ],
  AGED_RECEIVABLES: [
    'ENTITY',
    'CUSTOMER',
    'NAME',
    'AS_OF',
    'NOT_DUE',
    'DAYS30',
    'DAYS60',
    'DAYS90',
    'DAYS180',
    'DAYS360',
    'OVER360',
    'TOTAL',
  ],
  PARTICIPATIONS: [
    'HOLDER',
    'SUBSIDIARY',
    'INTEREST',
    'ACQUIRED',
    'CONTROL',
    'JOINT',
    'COST',
    'EQUITY',
    'GOODWILL_YEARS',
  ],
  LEASES: ['ENTITY', 'CODE', 'NAME', 'START', 'MONTHS', 'AMOUNT', 'FREQUENCY', 'ADVANCE', 'RATE'],
  EMPLOYEES: ['ENTITY', 'CODE', 'BIRTH', 'HIRE', 'SALARY'],
};

/** Header row and the field held by each column of a reference sheet. */
export function TableColumns({
  config,
  rows,
  onChange,
}: {
  config: TableConfig;
  rows: string[][];
  onChange: (config: TableConfig) => void;
}) {
  const { t, tc } = useCodeT();
  const headers = rows[config.headerRow - 1] ?? [];
  const sample = (index: number) =>
    rows
      .slice(config.headerRow, config.headerRow + 3)
      .map((r) => r[index] ?? '')
      .filter(Boolean)
      .join(' · ');
  return (
    <div className="flex flex-col gap-4">
      <div className="max-w-40">
        <Field label={t('import.table.headerRow')}>
          {(p) => (
            <Input
              id={p.id}
              type="number"
              min={1}
              max={Math.max(1, rows.length - 1)}
              value={config.headerRow}
              onChange={(e) => {
                const headerRow = Math.max(1, Number(e.target.value) || 1);
                const hdr = rows[headerRow - 1] ?? [];
                onChange({
                  ...config,
                  headerRow,
                  columns: hdr.map((h, index) => ({
                    index,
                    header: h,
                    field: config.columns.find((c) => c.index === index)?.field ?? 'IGNORE',
                  })),
                });
              }}
              data-testid="table-header-row"
            />
          )}
        </Field>
      </div>
      <div className="relative overflow-x-auto">
        <table className="w-full min-w-[560px] text-body" data-testid="table-columns">
          <thead>
            <tr className="border-b border-border text-caption text-text-2">
              <th scope="col" className="py-2 pe-3 text-start font-medium">
                {t('import.columns.source')}
              </th>
              <th scope="col" className="py-2 pe-3 text-start font-medium">
                {t('import.columns.samples')}
              </th>
              <th scope="col" className="w-56 py-2 text-start font-medium">
                {t('import.columns.target')}
              </th>
            </tr>
          </thead>
          <tbody>
            {config.columns.map((c) => (
              <tr key={c.index} className="border-b border-border last:border-0">
                <td className="py-2 pe-3">
                  <span className="me-2 inline-grid min-w-6 place-items-center rounded-sm bg-surface-2 px-1 text-caption font-medium text-text-2">
                    {columnName(c.index)}
                  </span>
                  <span className="font-medium">{headers[c.index] || '—'}</span>
                </td>
                <td className="max-w-56 truncate py-2 pe-3 text-small text-text-2">
                  {sample(c.index) || '—'}
                </td>
                <td className="py-2">
                  <Select
                    aria-label={t('import.columns.fieldOf', { column: columnName(c.index) })}
                    value={c.field}
                    onChange={(e) =>
                      onChange({
                        ...config,
                        columns: config.columns.map((x) =>
                          x.index === c.index ? { ...x, field: e.target.value as TableField } : x,
                        ),
                      })
                    }
                    data-testid={`table-field-${c.index}`}
                  >
                    <option value="IGNORE">{t('import.fields.IGNORE')}</option>
                    {TABLE_FIELDS[config.kind].map((f) => (
                      <option key={f} value={f}>
                        {config.kind === 'PARTICIPATIONS' && f === 'COST'
                          ? t('import.templates.headers.sharesCost')
                          : tc(`import.tableFields.${f}`)}
                      </option>
                    ))}
                  </Select>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
