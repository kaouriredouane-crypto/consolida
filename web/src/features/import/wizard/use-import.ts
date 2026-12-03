import { useMutation, useQueryClient } from '@tanstack/react-query';
import type { ImportBatch } from '@/backend/generated/ImportBatch';
import type { ImportCheck } from '@/backend/generated/ImportCheck';
import type { ImportConfig } from '@/backend/generated/ImportConfig';
import type { StageResult } from '@/backend/generated/StageResult';
import type { StructureView } from '@/backend/generated/StructureView';
import type { Version } from '@/backend/generated/Version';
import { rpc } from '@/project/use-project';
import { defaultConfig } from './config';
import { useWizard, type ImportMode } from './store';

export const IMPORTS_KEY = ['imports'] as const;
export const PROFILES_KEY = ['import-profiles'] as const;

/** Sends a sheet to the core, which analyses it and keeps it in memory. */
export function useStageSheet(structure: StructureView | undefined, versions: Version[]) {
  return useMutation({
    mutationFn: async (sheet: string) => {
      const { file } = useWizard.getState();
      const grid = file?.workbook.sheets.find((s) => s.name === sheet);
      if (!file || !grid) throw new Error('no sheet');
      const stage = await rpc<StageResult>({
        cmd: 'stageImport',
        args: { fileName: file.name, fileSha256: file.workbook.sha256, sheet, rows: grid.rows },
      });
      return { sheet, stage };
    },
    onSuccess: ({ sheet, stage }) => {
      if (!structure) return;
      const { kind, setStage } = useWizard.getState();
      const target = kind === 'DRIVERS' ? 'DRIVERS' : 'AMOUNTS';
      // A saved profile of the same kind recognised in the header (EX-I11).
      const profile = stage.profile && stage.profile.config.target === target ? stage.profile : null;
      const config = profile ? profile.config : defaultConfig(stage.analysis, structure, versions, target);
      setStage(sheet, stage, config, profile?.name ?? null);
    },
  });
}

/** Runs the controls (steps 6 to 8) on the current configuration. */
export function useCheck() {
  return useMutation({
    mutationFn: (config: ImportConfig) => rpc<ImportCheck>({ cmd: 'checkImport', args: config }),
    onSuccess: (check) => useWizard.getState().setCheck(check),
  });
}

/** Writes the batch (step 9). */
export function useCommit() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async ({
      config,
      mode,
      profile,
    }: {
      config: ImportConfig;
      mode: ImportMode;
      profile: string | null;
    }) => {
      // The profile is saved first: the core forgets the sheet once written.
      if (profile) await rpc({ cmd: 'saveImportProfile', args: { name: profile, config } });
      return rpc<ImportBatch>({ cmd: 'commitImport', args: { config, mode } });
    },
    onSuccess: (batch) => {
      useWizard.getState().finish(batch);
      void client.invalidateQueries({ queryKey: IMPORTS_KEY });
      void client.invalidateQueries({ queryKey: PROFILES_KEY });
    },
  });
}

/** Forgets the sheet kept by the core and empties the wizard. */
export async function discardImport() {
  useWizard.getState().reset();
  try {
    await rpc<null>({ cmd: 'discardImport' });
  } catch {
    // Nothing staged (or the project is locked): nothing to forget.
  }
}
