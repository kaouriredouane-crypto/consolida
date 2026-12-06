import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
const VIEWER = fileURLToPath(new URL('../../viewer/dist/index.html', import.meta.url));
const SNAPSHOT = fileURLToPath(new URL('./fixtures/share-snapshot.json', import.meta.url));

export interface QrMatrix {
  size: number;
  modules: boolean[];
}

export interface Served {
  url: string;
  pin: string;
  qr: QrMatrix;
  key: string;
  process: ChildProcessWithoutNullStreams;
  send: (command: 'revoke' | 'expire') => void;
}

/**
 * Starts one share on 127.0.0.1 with the real share server
 * (`consolida-share-server`, example `lan_fixture`) and reads its link,
 * PIN and QR code.
 */
export async function serve(): Promise<Served> {
  const child = spawn(
    'cargo',
    ['run', '-q', '-p', 'consolida-share-server', '--example', 'lan_fixture', '--', VIEWER, SNAPSHOT],
    { cwd: ROOT },
  );
  const first = await new Promise<string>((resolve, reject) => {
    const lines = createInterface({ input: child.stdout });
    lines.once('line', resolve);
    child.once('exit', (code) => reject(new Error(`lan_fixture exited (${code})`)));
  });
  const { url, pin, qr } = JSON.parse(first) as { url: string; pin: string; qr: QrMatrix };
  return {
    url,
    pin,
    qr,
    key: new URL(url).hash.slice('#k='.length),
    process: child,
    send: (command) => child.stdin.write(`${command}\n`),
  };
}
