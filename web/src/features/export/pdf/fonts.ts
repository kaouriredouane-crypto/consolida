import boldUrl from '@fontsource/inter/files/inter-latin-600-normal.woff?url';
import regularUrl from '@fontsource/inter/files/inter-latin-400-normal.woff?url';
import type { FontFiles } from '../write-pdf';

/** Inter, served with the application (no CDN, CLAUDE.md C2). */
export async function loadFonts(): Promise<FontFiles> {
  const read = async (url: string) => new Uint8Array(await (await fetch(url)).arrayBuffer());
  const [regular, bold] = await Promise.all([read(regularUrl), read(boldUrl)]);
  return { regular, bold };
}
