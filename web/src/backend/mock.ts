import init, { appInfo, allocateLargestRemainder, demoSnapshot, rpc } from '@/wasm/pkg/consolida_core';
import wasmUrl from '@/wasm/pkg/consolida_core_bg.wasm?url';
import type { AppError } from './generated/AppError';
import type { KpiSearch } from './generated/KpiSearch';
import type {
  AppInfo,
  Backend,
  BackupFile,
  BackupState,
  BackupStatus,
  DemoSnapshot,
  Money,
  ProjectStatus,
  RecentProject,
  Request,
} from './types';
import { BackendError } from './types';
import type { ShareFileRequest } from './generated/ShareFileRequest';
import type { ShareLanLink } from './generated/ShareLanLink';
import type { ShareLanRequest } from './generated/ShareLanRequest';
import type { ShareNetwork } from './generated/ShareNetwork';
import type { ShareView } from './generated/ShareView';

/**
 * Browser demo backend: consolida-core compiled to WebAssembly, with
 * in-memory demo data (ARCHITECTURE §1). Used by `pnpm dev:web`, the
 * Playwright tests and, later, the share viewer.
 *
 * The WASM module must be initialised before use (see `createMockBackend`).
 */
export class MockBackend implements Backend {
  readonly kind = 'mock' as const;

  appInfo(): Promise<AppInfo> {
    return call(() => JSON.parse(appInfo()) as AppInfo);
  }

  allocate(totalCents: Money, weights: readonly string[]): Promise<Money[]> {
    return call(() => JSON.parse(allocateLargestRemainder(totalCents, [...weights])) as Money[]);
  }

  demoSnapshot(): Promise<DemoSnapshot> {
    return call(() => JSON.parse(demoSnapshot()) as DemoSnapshot);
  }

  readonly hasFiles = false;

  rpc<T>(request: Request): Promise<T> {
    const answered = desktopDouble()?.rpc(request);
    if (answered !== undefined) return Promise.resolve(answered as T);
    // Argon2id runs synchronously in WASM: yield first so that the
    // interface can show its busy state.
    return new Promise((resolve) => setTimeout(resolve, 0)).then(() =>
      call(() => JSON.parse(rpc(JSON.stringify(request), Date.now())) as T),
    );
  }

  /** In the browser, a new project lives in memory only. */
  chooseNewProject(): Promise<string | null> {
    return Promise.resolve(null);
  }

  chooseOpenProject(): Promise<ProjectStatus | null> {
    return desktopOnly();
  }

  recentProjects(): Promise<RecentProject[]> {
    return Promise.resolve([]);
  }

  openRecent(): Promise<ProjectStatus> {
    return desktopOnly();
  }

  backupList(): Promise<BackupState> {
    return desktopOnly();
  }

  backupStatus(): Promise<BackupStatus> {
    const status = desktopDouble()?.backupStatus;
    return status ? Promise.resolve(status()) : desktopOnly();
  }

  backupNow(): Promise<BackupFile> {
    return desktopOnly();
  }

  backupRestore(): Promise<ProjectStatus> {
    return desktopOnly();
  }

  chooseBackupFolder(): Promise<string | null> {
    return desktopOnly();
  }

  saveFile(name: string, bytes: Uint8Array): Promise<boolean> {
    const blob = new Blob([bytes as BlobPart], { type: mimeOf(name) });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    return Promise.resolve(true);
  }

  /** In the browser demo, a new tab without access to this page. */
  async openKpiSearch(sector: string, index: number): Promise<void> {
    const searches = await this.rpc<KpiSearch[]>({ cmd: 'kpiSearches', args: { sector } });
    const url = searches[index]?.url;
    if (!url?.startsWith('https://www.google.com/search?q=')) {
      throw new BackendError('INVALID_INPUT', 'validation.sector');
    }
    window.open(url, '_blank', 'noopener,noreferrer');
  }

  /** No server in the browser: the Wi-Fi share needs the desktop. */
  shareNetwork(): Promise<ShareNetwork> {
    const double = desktopDouble();
    return Promise.resolve(double ? double.shareNetwork() : { addresses: [] });
  }

  shareLanCreate(request: ShareLanRequest): Promise<ShareLanLink> {
    const double = desktopDouble();
    return double ? Promise.resolve(double.shareLanCreate(request)) : desktopOnly();
  }

  listShares(): Promise<ShareView[]> {
    const double = desktopDouble();
    return double ? Promise.resolve(double.listShares()) : this.rpc<ShareView[]>({ cmd: 'listShares' });
  }

  /** No `cloudflared` in the browser: the Internet share needs the desktop. */
  shareTunnelAvailable(): Promise<boolean> {
    return Promise.resolve(desktopDouble()?.shareTunnelCreate !== undefined);
  }

  shareTunnelCreate(request: ShareFileRequest): Promise<ShareLanLink> {
    const create = desktopDouble()?.shareTunnelCreate;
    return create ? Promise.resolve(create(request)) : desktopOnly();
  }
}

const MIME: Record<string, string> = {
  xlsx: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  pptx: 'application/vnd.openxmlformats-officedocument.presentationml.presentation',
  pdf: 'application/pdf',
  json: 'application/json',
  html: 'text/html',
};

function mimeOf(name: string): string {
  return MIME[name.split('.').pop()?.toLowerCase() ?? ''] ?? 'application/octet-stream';
}

function call<T>(fn: () => T): Promise<T> {
  try {
    return Promise.resolve(fn());
  } catch (error) {
    return Promise.reject(toBackendError(error));
  }
}

/** The WASM core throws errors whose message is a serialized `AppError`. */
function toBackendError(error: unknown): BackendError {
  const message = error instanceof Error ? error.message : String(error);
  try {
    const parsed = JSON.parse(message) as Partial<AppError>;
    if (typeof parsed.code === 'string' && typeof parsed.messageKey === 'string') {
      return new BackendError(parsed.code, parsed.messageKey, parsed.details ?? undefined);
    }
  } catch {
    // Not a serialized AppError: fall through.
  }
  return new BackendError('CORE', 'errors.core', message);
}

/**
 * Stand-in for the desktop share server, set by the end-to-end tests only
 * (`window.__CONSOLIDA_E2E__`): the browser demo cannot serve a Wi-Fi
 * share. This module is never part of the desktop build.
 */
interface DesktopDouble {
  shareNetwork: () => ShareNetwork;
  shareLanCreate: (request: ShareLanRequest) => ShareLanLink;
  listShares: () => ShareView[];
  /** Internet share (tests of v0.9.2); absent: no `cloudflared`. */
  shareTunnelCreate?: (request: ShareFileRequest) => ShareLanLink;
  /** Save indicator of the top bar (tests of v2.0.1). */
  backupStatus?: () => BackupStatus;
  /** Answers some requests (revoke, unblock); `undefined` for the others. */
  rpc: (request: Request) => unknown;
}

function desktopDouble(): DesktopDouble | undefined {
  return (globalThis as { __CONSOLIDA_E2E__?: DesktopDouble }).__CONSOLIDA_E2E__;
}

function desktopOnly<T>(): Promise<T> {
  return Promise.reject(new BackendError('DESKTOP_ONLY', 'errors.desktopOnly'));
}

/** Loads the WASM core (served locally by Vite, never from a CDN). */
export async function createMockBackend(): Promise<MockBackend> {
  await init({ module_or_path: wasmUrl });
  return new MockBackend();
}
