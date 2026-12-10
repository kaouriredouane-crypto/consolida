import { create } from 'zustand';
import type { ImportBatch } from '@/backend/generated/ImportBatch';
import type { ImportCheck } from '@/backend/generated/ImportCheck';
import type { ImportConfig } from '@/backend/generated/ImportConfig';
import type { StageResult } from '@/backend/generated/StageResult';
import type { TableCheck } from '@/backend/generated/TableCheck';
import type { TableConfig } from '@/backend/generated/TableConfig';
import type { TableResult } from '@/backend/generated/TableResult';
import type { Workbook } from '../workbook';

export type ImportMode = 'ADD' | 'REPLACE';

/** What is imported: figures (the 9-step wizard) or a reference table. */
export type ImportKind =
  | 'AMOUNTS'
  | 'DRIVERS'
  | 'RATES'
  | 'ENTITIES'
  | 'BUS'
  | 'ASSETS'
  | 'INVESTMENTS'
  | 'RECEIVABLES'
  | 'AGED_RECEIVABLES'
  | 'PARTICIPATIONS'
  | 'LEASES'
  | 'EMPLOYEES';
export const IMPORT_KINDS: readonly ImportKind[] = [
  'AMOUNTS',
  'DRIVERS',
  'RATES',
  'ENTITIES',
  'BUS',
  'ASSETS',
  'INVESTMENTS',
  'RECEIVABLES',
  'AGED_RECEIVABLES',
  'PARTICIPATIONS',
  'LEASES',
  'EMPLOYEES',
];
export const isTableKind = (k: ImportKind): k is Exclude<ImportKind, 'AMOUNTS' | 'DRIVERS'> =>
  k !== 'AMOUNTS' && k !== 'DRIVERS';
/** Data of the entities (EDIT_DATA right), not reference tables (MANAGE_STRUCTURE). */
export const isEntityData = (k: ImportKind): boolean =>
  k === 'ASSETS' || k === 'INVESTMENTS' || k === 'RECEIVABLES' || k === 'AGED_RECEIVABLES' || k === 'LEASES';

export interface LoadedFile {
  name: string;
  size: number;
  workbook: Workbook;
}

interface WizardState {
  kind: ImportKind;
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
  /** Saved profile applied to this file (EX-I11), if any. */
  profile: string | null;
  table: TableConfig | null;
  tableCheck: TableCheck | null;
  tableDone: TableResult | null;
  setKind: (kind: ImportKind) => void;
  go: (step: number) => void;
  setFile: (file: LoadedFile | null) => void;
  setStage: (sheet: string, stage: StageResult, config: ImportConfig, profile: string | null) => void;
  dropProfile: (config: ImportConfig) => void;
  setTable: (table: TableConfig | null, check?: TableCheck | null) => void;
  finishTable: (result: TableResult) => void;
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
  profile: null,
  table: null,
  tableCheck: null,
  tableDone: null,
};

/** The sheet holds driver quantities (hundredths), not amounts. */
export const useDrivers = () => useWizard((s) => s.config?.target === 'DRIVERS');

/** State of the import wizard, kept while the user moves around the app. */
export const useWizard = create<WizardState>((set) => ({
  ...initial,
  kind: 'AMOUNTS',
  setKind: (kind) => set({ ...initial, kind }),
  go: (step) => set((s) => ({ step, reached: Math.max(s.reached, step) })),
  setFile: (file) => set({ ...initial, file }),
  setStage: (sheet, stage, config, profile) =>
    set({ sheet, stage, config, profile, check: null, table: null, tableCheck: null }),
  dropProfile: (config) => set({ config, profile: null, check: null }),
  setTable: (table, check = null) => set({ table, tableCheck: check }),
  finishTable: (tableDone) => set({ tableDone }),
  // Any change of the configuration invalidates the controls already run.
  setConfig: (config) => set((s) => ({ config, check: null, reached: Math.min(s.reached, 4) })),
  setCheck: (check) => set({ check }),
  setMode: (mode) => set({ mode }),
  finish: (done) => set({ done }),
  reset: () => set(initial),
}));
