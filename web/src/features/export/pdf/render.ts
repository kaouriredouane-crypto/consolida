import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XPage } from '../document';
import type { PdfExtras, PdfJob } from '../write-pdf';
import { spawnPdfWorker } from './spawn-pdf-worker';
import { pdfDictionary } from './translations';

type Translate = (key: string, values?: Record<string, string>) => string;
type Reply = { ok: true; bytes: Uint8Array } | { ok: false; message: string };

/** Writes the report in the PDF worker. */
export function renderPdf(
  pages: XPage[],
  ctx: ExportContext,
  tr: Translate,
  extras: PdfExtras,
): Promise<Uint8Array> {
  const worker = spawnPdfWorker();
  if (!worker) return Promise.reject(new Error('PDF export is not available in the mock-up'));
  const job: PdfJob = { pages, ctx, dict: pdfDictionary(tr), extras };
  return new Promise((resolve, reject) => {
    worker.onmessage = (event: MessageEvent<Reply>) => {
      worker.terminate();
      if (event.data.ok) resolve(event.data.bytes);
      else reject(new Error(event.data.message));
    };
    worker.onerror = (event) => {
      worker.terminate();
      reject(new Error(event.message));
    };
    worker.postMessage(job);
  });
}
