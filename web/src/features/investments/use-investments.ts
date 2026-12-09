import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { InvestmentKey } from '@/backend/generated/InvestmentKey';
import type { InvestmentSaveRequest } from '@/backend/generated/InvestmentSaveRequest';
import type { InvestmentsRequest } from '@/backend/generated/InvestmentsRequest';
import type { InvestmentsView } from '@/backend/generated/InvestmentsView';
import { rpc } from '@/project/use-project';

const KEY = 'investments';

/** Projects, payments and depreciation of a budget version (computed by the core). */
export function useInvestments(req: InvestmentsRequest | null) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<InvestmentsView>({ cmd: 'investments', args: req as InvestmentsRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
  });
}

/** Creates or edits a project (journaled); the cash plan changes too. */
export function useInvestmentSave() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: InvestmentSaveRequest) => rpc<null>({ cmd: 'investmentSave', args }),
    onSuccess: () => void client.invalidateQueries(),
  });
}

export function useInvestmentDelete() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: InvestmentKey) => rpc<null>({ cmd: 'investmentDelete', args }),
    onSuccess: () => void client.invalidateQueries(),
  });
}

/** Writes the planned depreciation to the version: every report changes. */
export function useInvestmentPublish() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: InvestmentsRequest) => rpc<InvestmentsView>({ cmd: 'investmentPublish', args }),
    onSuccess: () => void client.invalidateQueries(),
  });
}

/** `2027-04` → « avr. 27 » in the locale. */
export function monthLabel(m: string, locale: string): string {
  const [y, mo] = m.split('-').map(Number);
  return new Intl.DateTimeFormat(locale, { month: 'short', year: '2-digit' }).format(
    new Date(Date.UTC(y ?? 2000, (mo ?? 1) - 1, 1)),
  );
}

/** Basis points → « 20 % ». */
export function percent(bps: number, locale: string): string {
  return `${new Intl.NumberFormat(locale, { maximumFractionDigits: 2 }).format(bps / 100)} %`;
}
