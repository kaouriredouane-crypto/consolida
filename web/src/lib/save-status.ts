import type { BackupStatus } from '@/backend';

export type SaveTone = 'positive' | 'accent' | 'neutral' | 'warning';

/** What the save indicator of the top bar says (i18n key under `save`). */
export interface SaveLabel {
  key: 'folderMissing' | 'none' | 'justNow' | 'minutes' | 'hours' | 'days';
  count: number;
  tone: SaveTone;
}

/**
 * Wording of the save indicator: age of the last backup copy, rounded
 * down (« il y a 2 min »). A pending change shows the accent tone: the
 * next copy comes within 3 minutes.
 */
export function saveLabel(status: BackupStatus, nowS: number): SaveLabel {
  if (!status.folderAvailable) return { key: 'folderMissing', count: 0, tone: 'warning' };
  const tone: SaveTone = status.pending ? 'accent' : 'positive';
  if (status.lastAt === null) return { key: 'none', count: 0, tone: status.pending ? 'accent' : 'neutral' };
  const age = Math.max(0, nowS - status.lastAt);
  if (age < 60) return { key: 'justNow', count: 0, tone };
  if (age < 3_600) return { key: 'minutes', count: Math.floor(age / 60), tone };
  if (age < 86_400) return { key: 'hours', count: Math.floor(age / 3_600), tone };
  return { key: 'days', count: Math.floor(age / 86_400), tone };
}
