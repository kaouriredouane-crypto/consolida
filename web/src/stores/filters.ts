import { create } from 'zustand';
import type { Unit } from '@/lib/format';

export type ConsolidationMode = 'consolidated' | 'aggregated';

/** Common filter bar state (EX-D00). URL synchronisation arrives in phase 4. */
interface FiltersState {
  mode: ConsolidationMode;
  unit: Unit;
  allocation: boolean;
  setMode: (mode: ConsolidationMode) => void;
  setUnit: (unit: Unit) => void;
  setAllocation: (allocation: boolean) => void;
}

export const useFilters = create<FiltersState>((set) => ({
  mode: 'consolidated',
  unit: 'kMAD',
  allocation: false,
  setMode: (mode) => set({ mode }),
  setUnit: (unit) => set({ unit }),
  setAllocation: (allocation) => set({ allocation }),
}));
