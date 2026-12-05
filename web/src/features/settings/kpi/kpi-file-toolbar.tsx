import { useQueryClient } from '@tanstack/react-query';
import { Download, FileJson, Upload } from 'lucide-react';
import { useRef, useState } from 'react';
import type { KpiImportPreview } from '@/backend/generated/KpiImportPreview';
import type { KpiImportReport } from '@/backend/generated/KpiImportReport';
import { Button } from '@/components/ui/button';
import { useToasts } from '@/components/ui/toast';
import { useKpiFileDownload } from '@/features/kpis/kpi-file';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import { KpiImportPanel } from './kpi-import-panel';

/** Largest file read (the core checks it again). */
const MAX_BYTES = 1_000_000;

/** Import, export and blank model of the KPI file (EX-K04). */
export function KpiFileToolbar() {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const client = useQueryClient();
  const download = useKpiFileDownload();
  const input = useRef<HTMLInputElement>(null);
  const [file, setFile] = useState<{ text: string; preview: KpiImportPreview } | null>(null);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const read = async (f: File) => {
    setError(null);
    try {
      if (f.size > MAX_BYTES) {
        setFile({ text: '', preview: { error: 'kpiFile.errors.tooLarge', items: [] } });
        return;
      }
      const text = await f.text();
      const preview = await rpc<KpiImportPreview>({ cmd: 'kpiImportPreview', args: { text } });
      setFile({ text, preview });
    } catch (e) {
      push({ text: errorMessage(t, e) });
    }
  };
  const apply = async (replace: string[]) => {
    if (!file) return;
    setPending(true);
    try {
      const r = await rpc<KpiImportReport>({ cmd: 'kpiImportApply', args: { text: file.text, replace } });
      void client.invalidateQueries();
      push({
        text: t('kpiFile.done', {
          added: String(r.added),
          replaced: String(r.replaced),
          kept: String(r.kept),
          invalid: String(r.invalid),
        }),
      });
      setFile(null);
    } catch (e) {
      setError(errorMessage(t, e));
    } finally {
      setPending(false);
    }
  };

  return (
    <>
      <Button
        variant="secondary"
        onClick={download.template}
        disabled={download.busy !== null}
        data-testid="kpi-template"
      >
        <FileJson aria-hidden="true" />
        {t('kpiFile.template')}
      </Button>
      <Button
        variant="secondary"
        onClick={download.exportKpis}
        disabled={download.busy !== null}
        data-testid="kpi-export"
      >
        <Download aria-hidden="true" />
        {t('kpiFile.export')}
      </Button>
      <Button variant="secondary" onClick={() => input.current?.click()} data-testid="kpi-import">
        <Upload aria-hidden="true" />
        {t('kpiFile.import')}
      </Button>
      <input
        ref={input}
        type="file"
        accept=".json,application/json"
        className="sr-only"
        tabIndex={-1}
        aria-hidden="true"
        data-testid="kpi-import-input"
        onChange={(e) => {
          const f = e.target.files?.[0];
          e.target.value = '';
          if (f) void read(f);
        }}
      />
      {file ? (
        <KpiImportPanel
          key={file.text.length}
          preview={file.preview}
          pending={pending}
          error={error}
          onApply={(replace) => void apply(replace)}
          onClose={() => setFile(null)}
        />
      ) : null}
    </>
  );
}
