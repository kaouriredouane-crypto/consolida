import { FileDown, Loader2 } from 'lucide-react';
import { useState } from 'react';
import { getBackend } from '@/backend';
import type { PedagogyExport } from '@/backend/generated/PedagogyExport';
import type { WorkbookKind } from '@/backend/generated/WorkbookKind';
import { Button } from '@/components/ui/button';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import { exportFileName, writeExport } from './write-export';

/** Excel export of the imported workbook, values only (EX-PE72). */
export function ExportButton({ kind }: { kind: WorkbookKind }) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const [busy, setBusy] = useState(false);
  const run = async () => {
    setBusy(true);
    try {
      const book = await rpc<PedagogyExport>({ cmd: 'pedagogyExport', args: { kind } });
      const name = exportFileName(book.source);
      const bytes = await writeExport(book, (k) => tc(k));
      const saved = await (await getBackend()).saveFile(name, bytes);
      if (saved) push({ text: t('pedagogy.export.saved', { file: name }) });
    } catch (e) {
      push({ text: errorMessage(t, e) });
    } finally {
      setBusy(false);
    }
  };
  return (
    <Button
      variant="ghost"
      size="icon"
      aria-label={t('pedagogy.export.button')}
      title={t('pedagogy.export.button')}
      onClick={() => void run()}
      disabled={busy}
      data-testid="pedagogy-export"
    >
      {busy ? (
        <Loader2 className="size-4 animate-spin" aria-hidden="true" />
      ) : (
        <FileDown className="size-4" aria-hidden="true" />
      )}
    </Button>
  );
}
