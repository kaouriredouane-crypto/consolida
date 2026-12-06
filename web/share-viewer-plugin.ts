import { execSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath, URL } from 'node:url';
import type { Plugin } from 'vite';

const ID = 'virtual:share-viewer';
const RESOLVED = `\0${ID}`;
const viewerDir = fileURLToPath(new URL('../viewer', import.meta.url));
const viewerHtml = fileURLToPath(new URL('../viewer/dist/index.html', import.meta.url));

/**
 * `virtual:share-viewer`: the single-file share viewer (`viewer/`) as a
 * string, into which a share file embeds its sealed snapshot (PRD §12,
 * channel 3). A production build always rebuilds the viewer; the dev
 * server and the tests build it only when it is missing.
 *
 * The desktop build also writes it as `share-viewer.txt`, the page served
 * by the share server on the local network (channel 1). The `.txt` name
 * keeps it out of the processing of HTML pages by the desktop shell.
 */
export function shareViewer(): Plugin {
  let isBuild = false;
  let desktop = false;
  let built = false;
  return {
    name: 'consolida-share-viewer',
    configResolved(config) {
      isBuild = config.command === 'build' && !config.mode.startsWith('test');
      desktop = config.command === 'build' && config.mode === 'tauri';
    },
    resolveId(id) {
      return id === ID ? RESOLVED : null;
    },
    load(id) {
      if (id !== RESOLVED) return null;
      if (!built && (isBuild || !existsSync(viewerHtml))) {
        // Through the shell: on Windows `pnpm` is a `.cmd` script, which
        // cannot be started directly (fixed command, no user input).
        execSync('pnpm run build', { cwd: viewerDir, stdio: 'ignore' });
        built = true;
      }
      return `export default ${JSON.stringify(readFileSync(viewerHtml, 'utf8'))};`;
    },
    generateBundle() {
      if (!desktop) return;
      this.emitFile({
        type: 'asset',
        fileName: 'share-viewer.txt',
        source: readFileSync(viewerHtml, 'utf8'),
      });
    },
  };
}
