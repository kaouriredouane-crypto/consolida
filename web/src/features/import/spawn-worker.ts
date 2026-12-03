/** Starts the workbook reader worker (replaced by a stub in the single-file mock-up). */
export function spawnWorker(): Worker | null {
  return new Worker(new URL('./workbook.worker.ts', import.meta.url), { type: 'module' });
}
