import type { ColumnSpec } from '@/backend/generated/ColumnSpec';
import type { ImportField } from '@/backend/generated/ImportField';
import { Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { columnName, FIELDS, hasPeriod, periodFromKey, periodKey } from './config';
import { usePeriodText } from './period-text';
import { useDrivers, useWizard } from './store';

/** Fields named differently for a sheet of driver quantities. */
const DRIVER_LABELS: readonly ImportField[] = ['ACCOUNT_CODE', 'ACCOUNT_LABEL', 'AMOUNT', 'ACCOUNT_COLUMN'];

const PERIOD_KEYS = [
  ...Array.from({ length: 12 }, (_, i) => `m:${i + 1}`),
  'q:1',
  'q:2',
  'q:3',
  'q:4',
  'h:1',
  'h:2',
  'y',
];

/** First non-empty values of a column, to recognise it. */
function samples(rows: string[][], index: number, first: number, last: number): string[] {
  const out: string[] = [];
  for (let r = first - 1; r < Math.min(last, rows.length) && out.length < 3; r += 1) {
    const v = rows[r]?.[index];
    if (v) out.push(v);
  }
  return out;
}

/** Step 4: what each column holds (and, for an amount, its period). */
export function ColumnsStep() {
  const { t, tc } = useCodeT();
  const periodText = usePeriodText();
  const { file, sheet, config, setConfig } = useWizard();
  const drivers = useDrivers();
  if (!file || !config) return null;
  // A driver sheet has no partner and is not a trial balance.
  const fields = drivers ? FIELDS.filter((f) => !['PARTNER', 'DEBIT', 'CREDIT'].includes(f)) : FIELDS;
  const fieldLabel = (f: ImportField) =>
    tc(drivers && DRIVER_LABELS.includes(f) ? `import.driverFields.${f}` : `import.fields.${f}`);
  const rows = file.workbook.sheets.find((s) => s.name === sheet)?.rows ?? [];
  const update = (index: number, patch: Partial<ColumnSpec>) =>
    setConfig({
      ...config,
      columns: config.columns.map((c) => (c.index === index ? { ...c, ...patch } : c)),
    });
  return (
    <div className="flex flex-col gap-5">
      <div>
        <h2 className="text-h2 font-semibold">{t('import.columns.title')}</h2>
        <p className="mt-1 text-small text-text-2">{t('import.columns.subtitle')}</p>
      </div>
      <div className="relative overflow-x-auto">
        <table className="w-full min-w-[640px] text-body" data-testid="import-columns">
          <thead>
            <tr className="border-b border-border text-start text-caption text-text-2">
              <th scope="col" className="py-2 pe-3 text-start font-medium">
                {t('import.columns.source')}
              </th>
              <th scope="col" className="py-2 pe-3 text-start font-medium">
                {t('import.columns.samples')}
              </th>
              <th scope="col" className="w-52 py-2 pe-3 text-start font-medium">
                {t('import.columns.target')}
              </th>
              <th scope="col" className="w-44 py-2 text-start font-medium">
                {t('import.columns.period')}
              </th>
            </tr>
          </thead>
          <tbody>
            {config.columns.map((c) => {
              const detected = periodKey(c.period);
              const keys =
                detected && !PERIOD_KEYS.includes(detected) ? [detected, ...PERIOD_KEYS] : PERIOD_KEYS;
              return (
                <tr key={c.index} className="border-b border-border last:border-0">
                  <td className="py-2 pe-3 align-middle">
                    <span className="me-2 inline-grid min-w-6 place-items-center rounded-sm bg-surface-2 px-1 text-caption font-medium text-text-2">
                      {columnName(c.index)}
                    </span>
                    <span className="font-medium">{c.header || '—'}</span>
                  </td>
                  <td className="max-w-56 truncate py-2 pe-3 align-middle text-small text-text-2">
                    {samples(rows, c.index, config.firstRow, config.lastRow).join(' · ') || '—'}
                  </td>
                  <td className="py-2 pe-3 align-middle">
                    <Select
                      aria-label={t('import.columns.fieldOf', { column: columnName(c.index) })}
                      value={c.field}
                      onChange={(e) => {
                        const field = e.target.value as ImportField;
                        update(c.index, { field, period: hasPeriod(field) ? c.period : null });
                      }}
                      data-testid={`import-field-${c.index}`}
                    >
                      {fields.map((f) => (
                        <option key={f} value={f}>
                          {fieldLabel(f)}
                        </option>
                      ))}
                    </Select>
                  </td>
                  <td className="py-2 align-middle">
                    {hasPeriod(c.field) ? (
                      <Select
                        aria-label={t('import.columns.periodOf', { column: columnName(c.index) })}
                        value={detected}
                        onChange={(e) => update(c.index, { period: periodFromKey(e.target.value) })}
                        data-testid={`import-period-${c.index}`}
                      >
                        <option value="">{t('import.columns.noPeriod')}</option>
                        {keys.map((k) => (
                          <option key={k} value={k}>
                            {periodText(periodFromKey(k))}
                          </option>
                        ))}
                      </Select>
                    ) : (
                      <span className="text-small text-text-3">—</span>
                    )}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      <p className="text-caption text-text-3">{t('import.columns.help')}</p>
    </div>
  );
}
