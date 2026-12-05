/** Starts the PDF writer worker (replaced by a stub in the single-file mock-up). */
export function spawnPdfWorker(): Worker | null {
  return new Worker(new URL('./pdf.worker.ts', import.meta.url), { type: 'module' });
}
