import type { SourceInfo } from '@/backend/generated/SourceInfo';
import { useImports } from '@/features/import/history/use-history';
import { useCodeT } from '@/lib/i18n-helpers';

/** Date of the last batch read: the extraction the figures come from. */
function useExtractedOn(sources: SourceInfo): string | null {
  const { locale } = useCodeT();
  const imports = useImports();
  const batch = imports.data?.find((b) => b.id === sources.lastBatch);
  if (!batch) return null;
  const date = new Date(batch.createdAt);
  return Number.isNaN(date.getTime()) ? null : date.toLocaleDateString(locale);
}

/**
 * Source line of a visual (DESIGN §6.3): « Source : Consolida, versions …,
 * lots n° x à y, extraction du jj/mm/aaaa ».
 */
export function useSourceText(sources: SourceInfo | undefined, labelOf: (code: string) => string): string {
  const { t } = useCodeT();
  const empty: SourceInfo = { versions: [], lines: 0, batchCount: 0, firstBatch: null, lastBatch: null };
  const s = sources ?? empty;
  const on = useExtractedOn(s);
  const versions = s.versions.map(labelOf).join(t('dashboard.source.and'));
  const parts = [
    t(s.versions.length > 1 ? 'dashboard.source.versionsMany' : 'dashboard.source.versionsOne', { versions }),
  ];
  if (s.firstBatch !== null && s.lastBatch !== null) {
    parts.push(
      s.firstBatch === s.lastBatch
        ? t('dashboard.source.batch', { batch: String(s.firstBatch) })
        : t('dashboard.source.batches', { first: String(s.firstBatch), last: String(s.lastBatch) }),
    );
  } else {
    parts.push(t('dashboard.source.noBatch'));
  }
  if (on) parts.push(t('dashboard.source.extracted', { date: on }));
  return `${t('dashboard.source.prefix')}${parts.join(', ')}`;
}
