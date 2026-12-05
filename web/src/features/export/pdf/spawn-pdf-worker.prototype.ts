/**
 * The single-file mock-up (prototype.html) cannot ship a separate worker
 * file: it has no PDF export.
 */
export function spawnPdfWorker(): Worker | null {
  return null;
}
