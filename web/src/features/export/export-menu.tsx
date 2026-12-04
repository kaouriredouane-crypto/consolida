import { FileDown, FileSpreadsheet, Loader2 } from 'lucide-react';
import { useState } from 'react';
import { getBackend } from '@/backend';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { ExportFormat } from '@/backend/generated/ExportFormat';
import { Button } from '@/components/ui/button';
import { Popover } from '@/components/ui/popover';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, useCan } from '@/project/use-project';
import { useExportStore } from './export-store';
import { fileName, writeXlsx } from './write-xlsx';

/**
 * « Exporter » button of the page header (PRD §14). Hidden for the roles
 * that may not export, and while the page has nothing to export.
 */
export function ExportMenu() {
  const { t, tc } = useCodeT();
  const entry = useExportStore((s) => s.entry);
  const allowed = useCan('SHARE_EXPORT');
  const push = useToasts((s) => s.push);
  const [mask, setMask] = useState(true);
  const [busy, setBusy] = useState<ExportFormat | null>(null);
  const [open, setOpen] = useState(false);
  if (!entry || !allowed) return null;

  const run = async (format: ExportFormat) => {
    setBusy(format);
    setOpen(false);
    try {
      const ctx = await rpc<ExportContext>({
        cmd: 'exportStart',
        args: { pages: [entry.page], format, maskNames: mask },
      });
      const page = entry.build(ctx);
      const name = fileName(ctx.holdingName, page.title, ctx.generatedAt, 'xlsx');
      const bytes = await writeXlsx([page], ctx, (k, v) => tc(k, v));
      const saved = await (await getBackend()).saveFile(name, bytes);
      if (saved) push({ text: t('export.saved', { file: name }) });
    } catch (e) {
      push({ text: errorMessage(t, e) });
    } finally {
      setBusy(null);
    }
  };

  return (
    <Popover
      label={t('export.title')}
      className="w-72"
      open={open}
      onOpenChange={setOpen}
      trigger={
        <Button variant="secondary" data-testid="export-menu" disabled={busy !== null}>
          {busy ? <Loader2 className="animate-spin" aria-hidden="true" /> : <FileDown aria-hidden="true" />}
          {t('export.button')}
        </Button>
      }
    >
      <div className="flex flex-col gap-3">
        <p className="text-small font-semibold text-text">{t('export.title')}</p>
        <Button
          variant="ghost"
          className="justify-start"
          data-testid="export-xlsx"
          disabled={busy !== null}
          onClick={() => void run('XLSX')}
        >
          <FileSpreadsheet aria-hidden="true" />
          <span className="flex flex-col items-start">
            <span>{t('export.xlsx')}</span>
            <span className="text-caption font-normal text-text-3">{t('export.xlsxHint')}</span>
          </span>
        </Button>
        <label className="flex items-start gap-2 border-t border-border pt-3 text-small text-text-2">
          <input
            type="checkbox"
            className="mt-0.5 size-4 accent-[var(--accent)]"
            checked={mask}
            onChange={(e) => setMask(e.target.checked)}
            data-testid="export-mask"
          />
          <span>{t('export.mask')}</span>
        </label>
      </div>
    </Popover>
  );
}
