import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import { columnName } from './config';

const MAX_COLUMNS = 24;

interface GridPreviewProps {
  rows: string[][];
  headerRow: number;
  firstRow: number;
  lastRow: number;
  /** Rows shown (1-based, inclusive). */
  from: number;
  to: number;
}

/**
 * The sheet as the user knows it: row numbers, column letters, header row
 * highlighted and rows outside the data range faded.
 */
export function GridPreview({ rows, headerRow, firstRow, lastRow, from, to }: GridPreviewProps) {
  const { t } = useCodeT();
  const shown = rows.slice(from - 1, to);
  const width = Math.min(
    MAX_COLUMNS,
    shown.reduce((m, r) => Math.max(m, r.length), 0),
  );
  return (
    <div className="relative overflow-auto rounded-md border border-border" data-testid="import-grid">
      <table className="w-full border-collapse text-caption">
        <caption className="sr-only">{t('import.range.preview')}</caption>
        <thead className="sticky top-0 bg-surface-2 text-text-3">
          <tr>
            <th scope="col" className="w-10 px-2 py-1" />
            {Array.from({ length: width }, (_, c) => (
              <th key={c} scope="col" className="px-2 py-1 text-start font-medium">
                {columnName(c)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {shown.map((row, i) => {
            const n = from + i;
            const header = n === headerRow;
            const data = n >= firstRow && n <= lastRow;
            return (
              <tr
                key={n}
                className={cn(
                  'border-t border-border',
                  header ? 'bg-accent-soft font-semibold text-text' : data ? 'text-text' : 'text-text-3',
                )}
              >
                <th scope="row" className="px-2 py-1 text-end font-normal text-text-3 tabular">
                  {n}
                </th>
                {Array.from({ length: width }, (_, c) => (
                  <td key={c} className="max-w-48 truncate px-2 py-1 whitespace-nowrap" title={row[c] ?? ''}>
                    {row[c] ?? ''}
                  </td>
                ))}
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
