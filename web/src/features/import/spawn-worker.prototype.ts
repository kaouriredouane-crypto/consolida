/**
 * The single-file mock-up (prototype.html) cannot ship a separate worker
 * file: the workbook is read on the main thread instead.
 */
export function spawnWorker(): Worker | null {
  return null;
}
