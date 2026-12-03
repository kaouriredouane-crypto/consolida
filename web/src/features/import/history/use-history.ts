import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { BatchDetail } from '@/backend/generated/BatchDetail';
import type { ImportBatch } from '@/backend/generated/ImportBatch';
import { rpc } from '@/project/use-project';
import { IMPORTS_KEY } from '../wizard/use-import';

export function useImports() {
  return useQuery({ queryKey: IMPORTS_KEY, queryFn: () => rpc<ImportBatch[]>({ cmd: 'listImports' }) });
}

export function useImportDetail(id: number | null) {
  return useQuery({
    queryKey: [...IMPORTS_KEY, 'detail', id],
    queryFn: () => rpc<BatchDetail>({ cmd: 'importDetail', args: { id: id ?? 0 } }),
    enabled: id !== null,
  });
}

export function useCancelImport() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: number) => rpc<ImportBatch>({ cmd: 'cancelImport', args: { id } }),
    onSuccess: () => void client.invalidateQueries({ queryKey: IMPORTS_KEY }),
  });
}
