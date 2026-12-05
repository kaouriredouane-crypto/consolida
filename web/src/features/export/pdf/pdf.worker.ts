import { writePdf, type PdfJob } from '../write-pdf';
import { loadFonts } from './fonts';
import { fromDictionary } from './translations';

// Writes the PDF report off the main thread. It also has to: pdf-lib sets
// `toString` on its prototypes, which the frozen Object.prototype of the
// window (harden.ts) forbids; a worker has a realm of its own.
self.onmessage = async (event: MessageEvent<PdfJob>) => {
  try {
    const { pages, ctx, dict, extras } = event.data;
    const bytes = await writePdf(pages, ctx, fromDictionary(dict), await loadFonts(), extras);
    self.postMessage({ ok: true, bytes }, { transfer: [bytes.buffer] });
  } catch (e) {
    self.postMessage({ ok: false, message: e instanceof Error ? e.message : String(e) });
  }
};
