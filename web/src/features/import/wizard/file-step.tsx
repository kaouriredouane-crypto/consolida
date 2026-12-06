import { AlertTriangle, FileSpreadsheet, Loader2, Upload } from 'lucide-react';
import { useState, type DragEvent } from 'react';
import { useCodeT } from '@/lib/i18n-helpers';
import { cn } from '@/lib/cn';
import { formatInteger } from '@/lib/format';
import { readFile } from '../read-file';
import { acceptedFile, MAX_FILE_BYTES, ReadError } from '../workbook';
import { useWizard } from './store';

const ACCEPT = '.xlsx,.xlsm,.xls,.ods,.csv,.txt';

function sizeText(bytes: number, locale: string): string {
  if (bytes < 1024 * 1024) return `${new Intl.NumberFormat(locale).format(Math.ceil(bytes / 1024))} Ko`;
  return `${new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(bytes / 1024 / 1024)} Mo`;
}

/** Step 1: choose the file; it is read and fingerprinted on this computer. */
export function FileStep({ onRead, staging }: { onRead: (sheets: string[]) => void; staging: boolean }) {
  const { t, tc, locale } = useCodeT();
  const { file, stage, setFile } = useWizard();
  const [reading, setReading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [over, setOver] = useState(false);

  const load = async (picked: File | undefined) => {
    if (!picked) return;
    setError(null);
    if (!acceptedFile(picked.name)) return setError(t('import.read.format'));
    if (picked.size > MAX_FILE_BYTES) return setError(t('import.read.tooBig'));
    setReading(true);
    try {
      const workbook = await readFile(picked);
      setFile({ name: picked.name, size: picked.size, workbook });
      onRead(workbook.sheets.map((s) => s.name));
    } catch (e) {
      setFile(null);
      setError(tc(e instanceof ReadError ? e.key : 'import.read.corrupt'));
    } finally {
      setReading(false);
    }
  };
  const onDrop = (e: DragEvent) => {
    e.preventDefault();
    setOver(false);
    void load(e.dataTransfer.files[0]);
  };

  return (
    <div className="flex flex-col gap-5">
      <div>
        <h2 className="text-h2 font-semibold">{t('import.file.title')}</h2>
        <p className="mt-1 text-small text-text-2">{t('import.file.subtitle')}</p>
      </div>
      <label
        onDragOver={(e) => {
          e.preventDefault();
          setOver(true);
        }}
        onDragLeave={() => setOver(false)}
        onDrop={onDrop}
        className={cn(
          'flex cursor-pointer flex-col items-center gap-3 rounded-lg border-2 border-dashed px-6 py-10 text-center transition-colors',
          'focus-within:border-accent focus-within:ring-2 focus-within:ring-accent/30',
          over ? 'border-accent bg-accent-soft' : 'border-border hover:border-text-3 hover:bg-surface-2',
        )}
      >
        {reading ? (
          <Loader2 className="size-8 animate-spin text-accent" aria-hidden="true" />
        ) : (
          <Upload className="size-8 text-text-3" aria-hidden="true" />
        )}
        <span className="text-body font-medium">
          {reading ? t('import.file.reading') : t('import.file.drop')}
        </span>
        <span className="text-caption text-text-2">{t('import.file.formats')}</span>
        <input
          type="file"
          accept={ACCEPT}
          className="sr-only"
          data-testid="import-file-input"
          disabled={reading}
          onChange={(e) => {
            void load(e.target.files?.[0]);
            e.target.value = '';
          }}
        />
      </label>
      {error ? (
        <p
          role="alert"
          className="rounded-sm bg-negative/10 px-4 py-2.5 text-small text-negative-text"
          data-testid="import-file-error"
        >
          {error}
        </p>
      ) : null}
      {file ? (
        <div
          className="flex items-start gap-3 rounded-md border border-border p-4"
          data-testid="import-file-card"
        >
          <FileSpreadsheet className="mt-0.5 size-5 shrink-0 text-accent" aria-hidden="true" />
          <dl className="grid min-w-0 flex-1 gap-x-6 gap-y-1 text-small sm:grid-cols-[auto_1fr]">
            <dt className="text-text-2">{t('import.file.name')}</dt>
            <dd className="truncate font-medium">{file.name}</dd>
            <dt className="text-text-2">{t('import.file.size')}</dt>
            <dd className="tabular">{sizeText(file.size, locale)}</dd>
            <dt className="text-text-2">{t('import.file.sheets')}</dt>
            <dd className="tabular">{formatInteger(file.workbook.sheets.length)}</dd>
            <dt className="text-text-2">{t('import.file.fingerprint')}</dt>
            <dd className="truncate font-mono text-caption" title={file.workbook.sha256}>
              {file.workbook.sha256.slice(0, 16)}…
            </dd>
          </dl>
          {staging ? (
            <Loader2 className="size-4 animate-spin text-text-3" aria-label={t('import.file.reading')} />
          ) : null}
        </div>
      ) : null}
      {stage?.duplicates.length ? (
        <div
          role="alert"
          className="flex gap-3 rounded-md bg-warning/12 px-4 py-3 text-small"
          data-testid="import-duplicate"
        >
          <AlertTriangle className="mt-0.5 size-4 shrink-0 text-warning-text" aria-hidden="true" />
          <div>
            <p className="font-medium text-warning-text">{t('import.file.duplicateTitle')}</p>
            <ul className="mt-1 text-text-2">
              {stage.duplicates.map((b) => (
                <li key={b.id}>
                  {t('import.file.duplicate', {
                    id: String(b.id),
                    date: new Date(b.createdAt).toLocaleString(locale),
                    user: b.createdBy,
                  })}
                </li>
              ))}
            </ul>
          </div>
        </div>
      ) : null}
      <p className="text-caption text-text-3">{t('import.file.local')}</p>
    </div>
  );
}
