import type { DocumentRow } from '@/backend/generated/DocumentRow';
import type { PaymentMode } from '@/backend/generated/PaymentMode';
import type { Tone } from '@/components/ui/status-chip';

/** VAT rates the core accepts (2026), basis points. */
export const VAT_RATES = [2000, 1000, 0] as const;

export const PAYMENT_MODES: PaymentMode[] = ['TRANSFER', 'CHEQUE', 'CASH', 'BILL', 'CARD'];

/** Default revenue account of a new line (CGNC, sales of services). */
export const DEFAULT_ACCOUNT = '7124';

/** Status of a document as the list shows it: draft, open, partly paid, settled. */
export type DocState = 'draft' | 'open' | 'partial' | 'settled' | 'credit';

export function docState(row: DocumentRow): DocState {
  if (row.document.status === 'DRAFT') return 'draft';
  if (row.document.kind === 'CREDIT_NOTE') return 'credit';
  const open = row.open ?? 0;
  if (open <= 0) return 'settled';
  return open < row.totals.total ? 'partial' : 'open';
}

export function stateTone(state: DocState): Tone {
  switch (state) {
    case 'draft':
      return 'neutral';
    case 'open':
      return 'warning';
    case 'partial':
      return 'accent';
    case 'settled':
      return 'positive';
    default:
      return 'neutral';
  }
}
