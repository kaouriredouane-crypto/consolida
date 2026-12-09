import type { ReceivableSourceKind } from '@/backend/generated/ReceivableSourceKind';

/** Translation keys of the aging buckets, in the order of the core. */
export const BUCKET_KEYS = ['notDue', 'd30', 'd60', 'd90', 'd180', 'd360', 'over360'] as const;

/** Translation key of a source of customer data. */
export function sourceKey(kind: ReceivableSourceKind | null): string {
  return kind === 'LEDGER'
    ? 'receivables.sources.ledger'
    : kind === 'AGED'
      ? 'receivables.sources.aged'
      : 'receivables.sources.none';
}
