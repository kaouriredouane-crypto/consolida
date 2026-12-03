import { Field, Input, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { GridPreview } from './grid-preview';
import { useWizard } from './store';

/** Step 2: sheet, header row and data rows. */
export function RangeStep({ onSheet, staging }: { onSheet: (sheet: string) => void; staging: boolean }) {
  const { t } = useCodeT();
  const { file, sheet, stage, config, setConfig } = useWizard();
  if (!file || !stage || !config) return null;
  const grid = file.workbook.sheets.find((s) => s.name === sheet);
  const total = stage.analysis.rows;
  const row = (name: 'headerRow' | 'firstRow' | 'lastRow', value: string) => {
    const n = Math.min(Math.max(Number.parseInt(value, 10) || 1, 1), Math.max(total, 1));
    setConfig({ ...config, [name]: n });
  };
  const invalid = config.headerRow >= config.firstRow || config.firstRow > config.lastRow;
  return (
    <div className="flex flex-col gap-5">
      <div>
        <h2 className="text-h2 font-semibold">{t('import.range.title')}</h2>
        <p className="mt-1 text-small text-text-2">{t('import.range.subtitle')}</p>
      </div>
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <Field label={t('import.range.sheet')}>
          {({ id }) => (
            <Select
              id={id}
              value={sheet}
              disabled={staging || file.workbook.sheets.length < 2}
              onChange={(e) => onSheet(e.target.value)}
              data-testid="import-sheet"
            >
              {file.workbook.sheets.map((s) => (
                <option key={s.name} value={s.name}>
                  {s.name}
                </option>
              ))}
            </Select>
          )}
        </Field>
        {(['headerRow', 'firstRow', 'lastRow'] as const).map((name) => (
          <Field key={name} label={t(`import.range.${name}`)}>
            {({ id }) => (
              <Input
                id={id}
                type="number"
                min={1}
                max={total}
                inputMode="numeric"
                className="tabular"
                value={config[name]}
                invalid={invalid}
                onChange={(e) => row(name, e.target.value)}
                data-testid={`import-${name}`}
              />
            )}
          </Field>
        ))}
      </div>
      {invalid ? (
        <p role="alert" className="text-small text-negative">
          {t('import.range.invalid')}
        </p>
      ) : (
        <p className="text-small text-text-2">
          {t('import.range.summary', {
            count: String(config.lastRow - config.firstRow + 1),
            total: String(total),
          })}
        </p>
      )}
      {grid ? (
        <GridPreview
          rows={grid.rows}
          headerRow={config.headerRow}
          firstRow={config.firstRow}
          lastRow={config.lastRow}
          from={Math.max(1, config.headerRow - 3)}
          to={Math.min(grid.rows.length, Math.max(config.headerRow - 3, 1) + 24)}
        />
      ) : null}
    </div>
  );
}
