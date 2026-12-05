import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { ProjectStatus } from '@/backend';
import type { HoldingSettings } from '@/backend/generated/HoldingSettings';
import type { SettingKind } from '@/backend/generated/SettingKind';
import type { SettingRecord } from '@/backend/generated/SettingRecord';
import type { SettingsView } from '@/backend/generated/SettingsView';
import { useToasts } from '@/components/ui/toast';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, STATUS_KEY } from '@/project/use-project';

export const SETTINGS_KEY = ['settings'] as const;

/** All reference data and holding options (read by any signed-in user). */
export function useSettings() {
  return useQuery({ queryKey: SETTINGS_KEY, queryFn: () => rpc<SettingsView>({ cmd: 'settings' }) });
}

/** Runs a settings command, then refreshes the settings and shows a toast. */
export function useSettingsMutation<V, R = unknown>(
  run: (vars: V) => Promise<R>,
  toastKey = 'settings.saved',
) {
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  const { tc } = useCodeT();
  return useMutation({
    mutationFn: run,
    onSuccess: () => {
      // Reports read the settings too (KPI, targets, groups, accounts).
      void client.invalidateQueries();
      push({ text: tc(toastKey) });
    },
  });
}

export function useSaveSetting() {
  return useSettingsMutation((record: SettingRecord) =>
    rpc<SettingRecord>({ cmd: 'saveSetting', args: record }),
  );
}

export function useDeleteSetting() {
  return useSettingsMutation(
    (args: { kind: SettingKind; key: string }) => rpc<null>({ cmd: 'deleteSetting', args }),
    'settings.deleted',
  );
}

/** Saves the holding options; the project status (name, accent) follows. */
export function useSaveHolding() {
  const client = useQueryClient();
  return useSettingsMutation(async (holding: HoldingSettings) => {
    const out = await rpc<{ holding: HoldingSettings; status: ProjectStatus }>({
      cmd: 'saveHolding',
      args: holding,
    });
    client.setQueryData(STATUS_KEY, out.status);
    return out;
  });
}
