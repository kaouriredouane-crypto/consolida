import { useMutation, useQueryClient } from '@tanstack/react-query';
import type { TableCheck } from '@/backend/generated/TableCheck';
import type { TableConfig } from '@/backend/generated/TableConfig';
import type { TableKind } from '@/backend/generated/TableKind';
import type { TableResult } from '@/backend/generated/TableResult';
import { rpc } from '@/project/use-project';
import { SETTINGS_KEY } from '../../settings/use-settings';
import { useWizard } from '../wizard/store';
import { IMPORTS_KEY } from '../wizard/use-import';

/** Detects the columns of the staged sheet, then checks them. */
export function useAnalyzeTable() {
  return useMutation({
    mutationFn: async (kind: TableKind) => {
      const config = await rpc<TableConfig>({ cmd: 'analyzeTable', args: { kind } });
      const check = await rpc<TableCheck>({ cmd: 'checkTable', args: config }).catch(() => null);
      return { config, check };
    },
    onSuccess: ({ config, check }) => useWizard.getState().setTable(config, check),
  });
}

/** Checks the sheet with the columns chosen by the user. */
export function useCheckTable() {
  return useMutation({
    mutationFn: (config: TableConfig) => rpc<TableCheck>({ cmd: 'checkTable', args: config }),
    onMutate: (config) => useWizard.getState().setTable(config, null),
    onSuccess: (check, config) => useWizard.getState().setTable(config, check),
  });
}

export function useCommitTable() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (config: TableConfig) => rpc<TableResult>({ cmd: 'commitTable', args: config }),
    onSuccess: (result) => {
      useWizard.getState().finishTable(result);
      void client.invalidateQueries({ queryKey: IMPORTS_KEY });
      void client.invalidateQueries({ queryKey: SETTINGS_KEY });
      void client.invalidateQueries({ queryKey: ['structure'] });
    },
  });
}
