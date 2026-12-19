import boldUrl from '@fontsource/inter/files/inter-latin-600-normal.woff?url';
import regularUrl from '@fontsource/inter/files/inter-latin-400-normal.woff?url';
import titleUrl from '@fontsource/source-serif-4/files/source-serif-4-latin-600-normal.woff?url';
import type { FontFiles } from '../write-pdf';

/** Inter and Source Serif 4, served with the application (no CDN, CLAUDE.md C2). */
export async function loadFonts(): Promise<FontFiles> {
  const read = async (url: string) => new Uint8Array(await (await fetch(url)).arrayBuffer());
  const [regular, bold, title] = await Promise.all([read(regularUrl), read(boldUrl), read(titleUrl)]);
  return { regular, bold, title };
}
