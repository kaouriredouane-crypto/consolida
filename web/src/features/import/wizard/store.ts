import { create } from 'zustand';
import type { ImportBatch } from '@/backend/generated/ImportBatch';
import type { ImportCheck } from '@/backend/generated/ImportCheck';
import type { ImportConfig } from '@/backend/generated/ImportConfig';
import type { StageResult } from '@/backend/generated/StageResult';
import type { Workbook } from '../workbook';

export type ImportMode = 'ADD' | 'REPLACE';

export interface LoadedFile {
  name: string;
  size: number;
  workbook: Workbook;
}

interface WizardState {
  step: number;
  /** Highest step reached: earlier ones can be revisited from the stepper. */
  reached: number;
  file: LoadedFile | null;
  sheet: string;
  stage: StageResult | null;
  config: ImportConfig | null;
  check: ImportCheck | null;
  mode: ImportMode;
  done: ImportBatch | null;
  go: (step: number) => void;
  setFile: (file: LoadedFile | null) => void;
  setStage: (sheet: string, stage: StageResult, config: ImportConfig) => void;
  setConfig: (config: ImportConfig) => void;
  setCheck: (check: ImportCheck | null) => void;
  setMode: (mode: ImportMode) => void;
  finish: (batch: ImportBatch) => void;
  reset: () => void;
}

const initial = {
  step: 0,
  reached: 0,
  file: null,
  sheet: '',
  stage: null,
  config: null,
  check: null,
  mode: 'ADD' as ImportMode,
  done: null,
};

/** State of the import wizard, kept while the user moves around the app. */
export const useWizard = create<WizardState>((set) => ({
  ...initial,
  go: (step) => set((s) => ({ step, reached: Math.max(s.reached, step) })),
  setFile: (file) => set({ ...initial, file }),
  setStage: (sheet, stage, config) => set({ sheet, stage, config, check: null }),
  // Any change of the configuration invalidates the controls already run.
  setConfig: (config) => set((s) => ({ config, check: null, reached: Math.min(s.reached, 4) })),
  setCheck: (check) => set({ check }),
  setMode: (mode) => set({ mode }),
  finish: (done) => set({ done }),
  reset: () => set(initial),
}));
