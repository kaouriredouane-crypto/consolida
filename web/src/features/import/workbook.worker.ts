import { ReadError, readWorkbook } from './workbook';

// Reads the workbook off the main thread, so a large file does not freeze
// the interface. Replies with the grids or an i18n error key.
self.onmessage = async (event: MessageEvent<{ data: ArrayBuffer; name: string }>) => {
  try {
    const workbook = await readWorkbook(event.data.data, event.data.name);
    self.postMessage({ ok: true, workbook });
  } catch (e) {
    self.postMessage({ ok: false, key: e instanceof ReadError ? e.key : 'import.read.corrupt' });
  }
};
