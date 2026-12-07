import { FileDown, FileSpreadsheet, FileText, Loader2, Presentation } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { getBackend } from '@/backend';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { Comment } from '@/backend/generated/Comment';
import type { ExportFormat } from '@/backend/generated/ExportFormat';
import { Button } from '@/components/ui/button';
import { Popover } from '@/components/ui/popover';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, useCan } from '@/project/use-project';
import type { XPage } from './document';
import { useExportStore } from './export-store';

type Translate = (key: string, values?: Record<string, string>) => string;
import { useReportStore } from './report-store';
import { renderPdf } from './pdf/render';
import { writePptx } from './write-pptx';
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

  /** PDF report: the page, its cover and the comments of its scope. */
  const pdf = async (page: XPage, ctx: ExportContext, tr: Translate) => {
    const info = useReportStore.getState().info;
    if (!info) return renderPdf([page], ctx, tr, {});
    const comments = await rpc<Comment[]>({ cmd: 'listComments', args: { version: info.scope.version } });
    return renderPdf([page], ctx, tr, { cover: info.cover, notes: info.notes(comments, ctx) });
  };

  const run = async (format: ExportFormat) => {
    setBusy(format);
    setOpen(false);
    try {
      const ctx = await rpc<ExportContext>({
        cmd: 'exportStart',
        args: { pages: [entry.page], format, maskNames: mask },
      });
      const page = entry.build(ctx);
      const ext = format.toLowerCase();
      const name = fileName(ctx.holdingName, page.title, ctx.generatedAt, ext);
      const tr = (k: string, v?: Record<string, string>) => tc(k, v);
      const bytes =
        format === 'PPTX'
          ? await writePptx([page], ctx, tr)
          : format === 'PDF'
            ? await pdf(page, ctx, tr)
            : await writeXlsx([page], ctx, tr);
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
      className="w-80"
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
        <FormatButton
          id="export-xlsx"
          icon={<FileSpreadsheet aria-hidden="true" />}
          label={t('export.xlsx')}
          hint={t('export.xlsxHint')}
          disabled={busy !== null}
          onClick={() => void run('XLSX')}
        />
        <FormatButton
          id="export-pptx"
          icon={<Presentation aria-hidden="true" />}
          label={t('export.pptx')}
          hint={t('export.pptxHint')}
          disabled={busy !== null}
          onClick={() => void run('PPTX')}
        />
        <FormatButton
          id="export-pdf"
          icon={<FileText aria-hidden="true" />}
          label={t('export.pdfLabel')}
          hint={t('export.pdfHint')}
          disabled={busy !== null}
          onClick={() => void run('PDF')}
        />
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

function FormatButton(props: {
  id: string;
  icon: ReactNode;
  label: string;
  hint: string;
  disabled: boolean;
  onClick: () => void;
}) {
  return (
    <Button
      variant="ghost"
      className="h-auto justify-start whitespace-normal py-1.5 text-start"
      data-testid={props.id}
      disabled={props.disabled}
      onClick={props.onClick}
    >
      {props.icon}
      <span className="flex flex-col items-start">
        <span>{props.label}</span>
        <span className="text-caption font-normal text-text-3">{props.hint}</span>
      </span>
    </Button>
  );
}
