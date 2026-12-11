import type { AppInfo } from './generated/AppInfo';
import type { DemoSnapshot } from './generated/DemoSnapshot';
import type { Money } from './generated/Money';
import type { ProjectStatus } from './generated/ProjectStatus';
import type { Request } from './generated/Request';
import type { ShareFileRequest } from './generated/ShareFileRequest';
import type { ShareLanLink } from './generated/ShareLanLink';
import type { ShareLanRequest } from './generated/ShareLanRequest';
import type { ShareNetwork } from './generated/ShareNetwork';
import type { ShareView } from './generated/ShareView';

export type { AppInfo, DemoSnapshot, Money, ProjectStatus, Request };

export interface RecentProject {
  index: number;
  name: string;
  folder: string;
}

export interface BackupFile {
  id: string;
  name: string;
  /** Unix time, seconds. */
  createdAt: number;
  manual: boolean;
  size: number;
}

export interface BackupState {
  folder: string;
  folderAvailable: boolean;
  backups: BackupFile[];
}

/** Save indicator of the top bar (desktop application). */
export interface BackupStatus {
  /** Date of the last backup, Unix seconds; null: none yet. */
  lastAt: number | null;
  /** Changes not yet copied: the next copy comes within 3 minutes. */
  pending: boolean;
  folderAvailable: boolean;
}

/** Where the business core runs. */
export type BackendKind = 'tauri' | 'mock';

/**
 * Single entry point between the interface and the business core
 * (ARCHITECTURE §9). The interface performs no business computation: it
 * calls the backend and only displays the results.
 */
export interface Backend {
  readonly kind: BackendKind;
  /** Identity of the running core. */
  appInfo(): Promise<AppInfo>;
  /**
   * Splits an amount (cents) proportionally to decimal weights with the
   * largest remainder method. The parts always sum to the total.
   */
  allocate(totalCents: Money, weights: readonly string[]): Promise<Money[]>;
  /** Demo data of the fictitious holding, computed by the core. */
  demoSnapshot(): Promise<DemoSnapshot>;
  /** Project operations (typed allow-list shared with the desktop). */
  rpc<T>(request: Request): Promise<T>;
  /** True in the desktop application (project files, backups). */
  readonly hasFiles: boolean;
  chooseNewProject(): Promise<string | null>;
  chooseOpenProject(): Promise<ProjectStatus | null>;
  recentProjects(): Promise<RecentProject[]>;
  openRecent(index: number): Promise<ProjectStatus>;
  backupList(): Promise<BackupState>;
  backupStatus(): Promise<BackupStatus>;
  backupNow(name: string): Promise<BackupFile>;
  backupRestore(id: string): Promise<ProjectStatus>;
  chooseBackupFolder(): Promise<string | null>;
  /**
   * Saves a file produced by the interface (an Excel template): « Save as »
   * dialog on the desktop, browser download in the demo. False if cancelled.
   */
  saveFile(name: string, bytes: Uint8Array): Promise<boolean>;
  /**
   * Opens the system browser on one prepared search of the KPI library
   * (EX-K04): only the sector and the index are given, the URL is built by
   * the core from fixed words.
   */
  openKpiSearch(sector: string, index: number): Promise<void>;
  /** Addresses of this computer on the local network (none in the demo). */
  shareNetwork(): Promise<ShareNetwork>;
  /**
   * Creates a share served on the local network (PRD §12, channel 1):
   * desktop only, the embedded server is started on the chosen address.
   */
  shareLanCreate(request: ShareLanRequest): Promise<ShareLanLink>;
  /** Shares of the project, with the network shares no longer served. */
  listShares(): Promise<ShareView[]>;
  /** Whether this installation carries `cloudflared` (none in the demo). */
  shareTunnelAvailable(): Promise<boolean>;
  /**
   * Creates a share served through a Cloudflare quick tunnel (PRD §12,
   * channel 2): desktop only, once the administrator enabled it.
   */
  shareTunnelCreate(request: ShareFileRequest): Promise<ShareLanLink>;
}

/** Error raised by a backend, translated by the interface (i18n key). */
export class BackendError extends Error {
  constructor(
    readonly code: string,
    readonly messageKey: string,
    readonly details?: string,
  ) {
    super(`${code}: ${messageKey}`);
    this.name = 'BackendError';
  }
}
