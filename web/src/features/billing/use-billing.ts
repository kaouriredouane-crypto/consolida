import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { BillingKey } from '@/backend/generated/BillingKey';
import type { BillingRequest } from '@/backend/generated/BillingRequest';
import type { BillingView } from '@/backend/generated/BillingView';
import type { CustomerSaveRequest } from '@/backend/generated/CustomerSaveRequest';
import type { DocumentSaveRequest } from '@/backend/generated/DocumentSaveRequest';
import type { PaymentSaveRequest } from '@/backend/generated/PaymentSaveRequest';
import type { Request } from '@/backend/generated/Request';
import { rpc } from '@/project/use-project';

const KEY = 'billing';

/** Customers, invoices, credit notes and receipts of an entity (computed by the core). */
export function useBilling(req: BillingRequest | null) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<BillingView>({ cmd: 'billing', args: req as BillingRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

/** Every write refreshes the billing page and the customer accounts, which read the same ledger. */
function useWrite<A, R>(send: (args: A) => Request) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: A) => rpc<R>(send(args)),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: [KEY] });
      void client.invalidateQueries({ queryKey: ['receivables'] });
    },
  });
}

export const useCustomerSave = () =>
  useWrite<CustomerSaveRequest, null>((args) => ({ cmd: 'customerSave', args }));
export const useCustomerDelete = () =>
  useWrite<BillingKey, null>((args) => ({ cmd: 'customerDelete', args }));
/** Saves a draft; returns its identifier. */
export const useDocumentSave = () =>
  useWrite<DocumentSaveRequest, string>((args) => ({ cmd: 'documentSave', args }));
export const useDocumentDelete = () =>
  useWrite<BillingKey, null>((args) => ({ cmd: 'documentDelete', args }));
/** Issues a draft; returns its number. */
export const useDocumentIssue = () =>
  useWrite<BillingKey, string>((args) => ({ cmd: 'documentIssue', args }));
/** Saves a receipt; returns its identifier. */
export const usePaymentSave = () =>
  useWrite<PaymentSaveRequest, string>((args) => ({ cmd: 'paymentSave', args }));
export const usePaymentDelete = () => useWrite<BillingKey, null>((args) => ({ cmd: 'paymentDelete', args }));
