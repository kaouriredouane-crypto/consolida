import { invoke } from '@tauri-apps/api/core';
import type { AppError } from './generated/AppError';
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

/** Production backend: typed IPC calls to the Rust shell (allow-listed commands). */
export class TauriBackend implements Backend {
  readonly kind = 'tauri' as const;

  appInfo(): Promise<AppInfo> {
    return command<AppInfo>('app_info');
  }

  allocate(totalCents: Money, weights: readonly string[]): Promise<Money[]> {
    return command<Money[]>('money_allocate', { totalCents, weights });
  }

  demoSnapshot(): Promise<DemoSnapshot> {
    return command<DemoSnapshot>('demo_snapshot');
  }

  readonly hasFiles = true;

  rpc<T>(request: Request): Promise<T> {
    return command<T>('rpc', { request });
  }

  chooseNewProject(): Promise<string | null> {
    return command<string | null>('project_choose_new');
  }

  chooseOpenProject(): Promise<ProjectStatus | null> {
    return command<ProjectStatus | null>('project_choose_open');
  }

  recentProjects(): Promise<RecentProject[]> {
    return command<RecentProject[]>('project_recent');
  }

  openRecent(index: number): Promise<ProjectStatus> {
    return command<ProjectStatus>('project_open_recent', { index });
  }

  backupList(): Promise<BackupState> {
    return command<BackupState>('backup_list');
  }

  backupStatus(): Promise<BackupStatus> {
    return command<BackupStatus>('backup_status');
  }

  backupNow(name: string): Promise<BackupFile> {
    return command<BackupFile>('backup_now', { name });
  }

  backupRestore(id: string): Promise<ProjectStatus> {
    return command<ProjectStatus>('backup_restore', { id });
  }

  chooseBackupFolder(): Promise<string | null> {
    return command<string | null>('backup_choose_folder');
  }

  saveFile(name: string, bytes: Uint8Array): Promise<boolean> {
    return command<boolean>('file_save', { name, bytes: Array.from(bytes) });
  }

  openKpiSearch(sector: string, index: number): Promise<void> {
    return command<null>('kpi_search_open', { sector, index }).then(() => undefined);
  }

  shareNetwork(): Promise<ShareNetwork> {
    return command<ShareNetwork>('share_network');
  }

  shareLanCreate(request: ShareLanRequest): Promise<ShareLanLink> {
    return command<ShareLanLink>('share_lan_create', { request });
  }

  listShares(): Promise<ShareView[]> {
    return command<ShareView[]>('share_list');
  }

  shareTunnelAvailable(): Promise<boolean> {
    return command<boolean>('share_tunnel_available');
  }

  shareTunnelCreate(request: ShareFileRequest): Promise<ShareLanLink> {
    return command<ShareLanLink>('share_tunnel_create', { request });
  }
}

async function command<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(name, args);
  } catch (error) {
    if (isAppError(error)) {
      throw new BackendError(error.code, error.messageKey, error.details ?? undefined);
    }
    throw new BackendError('IPC', 'errors.ipc', String(error));
  }
}

function isAppError(value: unknown): value is AppError {
  return typeof value === 'object' && value !== null && 'code' in value && 'messageKey' in value;
}
