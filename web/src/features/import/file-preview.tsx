import { FileSpreadsheet } from 'lucide-react';
import type { ImportSample } from '@/backend/generated/ImportSample';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';

/** Right-hand preview: the file and its detected header (DESIGN §5). */
export function FilePreview({ sample }: { sample: ImportSample }) {
  const { t } = useCodeT();
  const facts: [string, string][] = [
    [t('import.file.sheet'), sample.sheet],
    [t('import.file.rows'), `${sample.firstDataRow} → ${sample.lastDataRow}`],
    [t('import.file.fingerprint'), sample.fileSha256Short],
  ];
  return (
    <aside className="flex flex-col gap-4">
      <div className="flex items-start gap-3">
        <span className="grid size-10 shrink-0 place-items-center rounded-sm bg-positive/10 text-positive">
          <FileSpreadsheet className="size-5" aria-hidden="true" />
        </span>
        <div className="min-w-0">
          <p className="truncate text-body font-semibold">{sample.fileName}</p>
          <p className="text-caption text-text-3">{sample.sheets.join(' · ')}</p>
        </div>
      </div>
      <dl className="divide-y divide-border rounded-md border border-border text-small">
        {facts.map(([k, v]) => (
          <div key={k} className="flex justify-between gap-3 px-3 py-2">
            <dt className="text-text-2">{k}</dt>
            <dd className="font-medium tabular">{v}</dd>
          </div>
        ))}
      </dl>
      <div>
        <p className="caption-label mb-2 text-text-3">{t('import.file.preview')}</p>
        <div className="overflow-x-auto rounded-md border border-border">
          <table className="w-full text-caption">
            <tbody>
              {sample.preview.map((row, i) => (
                <tr
                  key={i}
                  className={cn(
                    'border-b border-border last:border-0',
                    i + 1 === sample.headerRow && 'bg-accent-soft font-semibold text-accent',
                    i + 1 < sample.headerRow && 'text-text-3',
                  )}
                >
                  <td className="w-6 border-e border-border bg-surface-2 px-1.5 py-1 text-center text-text-3 tabular">
                    {i + 1}
                  </td>
                  {row.slice(0, 4).map((cell, j) => (
                    <td key={j} className="max-w-32 truncate px-2 py-1 whitespace-nowrap tabular">
                      {cell}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p className="mt-2 text-caption text-text-3">{t('import.file.formats')}</p>
      </div>
    </aside>
  );
}
