import { ReadError, readWorkbook, type Workbook } from './workbook';

type Reply = { ok: true; workbook: Workbook } | { ok: false; key: string };

function inWorker(data: ArrayBuffer, name: string): Promise<Workbook> {
  return new Promise((resolve, reject) => {
    const worker = new Worker(new URL('./workbook.worker.ts', import.meta.url), { type: 'module' });
    worker.onmessage = (e: MessageEvent<Reply>) => {
      worker.terminate();
      if (e.data.ok) resolve(e.data.workbook);
      else reject(new ReadError(e.data.key));
    };
    worker.onerror = (e) => {
      e.preventDefault();
      worker.terminate();
      reject(new Error('worker'));
    };
    worker.postMessage({ data, name }, [data]);
  });
}

/**
 * Reads a file chosen by the user. Off the main thread when workers are
 * available (desktop and browser demo); the single-file mock-up opened
 * from disk reads it in place.
 */
export async function readFile(file: File): Promise<Workbook> {
  if (import.meta.env.MODE !== 'prototype' && typeof Worker !== 'undefined') {
    try {
      return await inWorker(await file.arrayBuffer(), file.name);
    } catch (e) {
      if (e instanceof ReadError) throw e;
      // The worker could not start: read on the main thread instead.
    }
  }
  return readWorkbook(await file.arrayBuffer(), file.name);
}
