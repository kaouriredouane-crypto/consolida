import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { EmployeeSaveRequest } from '@/backend/generated/EmployeeSaveRequest';
import type { IfrsDecideRequest } from '@/backend/generated/IfrsDecideRequest';
import type { IfrsView } from '@/backend/generated/IfrsView';
import type { LeaseSaveRequest } from '@/backend/generated/LeaseSaveRequest';
import type { RegisterKey } from '@/backend/generated/RegisterKey';
import type { Settings } from '@/backend/generated/Settings';
import type { StatementsRequest } from '@/backend/generated/StatementsRequest';
import type { Request } from '@/backend/generated/Request';
import { rpc } from '@/project/use-project';

const KEY = 'ifrs';

/** IFRS restatements proposed for a version and a month (computed by the core). */
export function useIfrs(req: StatementsRequest | null) {
  return useQuery({
    queryKey: [KEY, req],
    queryFn: () => rpc<IfrsView>({ cmd: 'ifrs', args: req as StatementsRequest }),
    enabled: req !== null,
    placeholderData: keepPreviousData,
    retry: false,
  });
}

/** Any write of the page: the core checks the rights and journals it. */
function useWrite<A>(build: (args: A) => Request) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (args: A) => rpc<null>(build(args)),
    onSuccess: () => void client.invalidateQueries({ queryKey: [KEY] }),
  });
}

export const useIfrsDecide = () => useWrite((args: IfrsDecideRequest) => ({ cmd: 'ifrsDecide', args }));
export const useLeaseSave = () => useWrite((args: LeaseSaveRequest) => ({ cmd: 'leaseSave', args }));
export const useLeaseDelete = () => useWrite((args: RegisterKey) => ({ cmd: 'leaseDelete', args }));
export const useEmployeeSave = () => useWrite((args: EmployeeSaveRequest) => ({ cmd: 'employeeSave', args }));
export const useEmployeeDelete = () => useWrite((args: RegisterKey) => ({ cmd: 'employeeDelete', args }));
export const useIfrsSettingsSave = () => useWrite((args: Settings) => ({ cmd: 'ifrsSettingsSave', args }));
