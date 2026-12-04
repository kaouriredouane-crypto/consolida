import { useEffect } from 'react';
import { create } from 'zustand';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { ExportPage } from '@/backend/generated/ExportPage';
import type { XPage } from './document';

/** What the page on screen can export, once its figures are loaded. */
export interface ExportEntry {
  page: ExportPage;
  build: (ctx: ExportContext) => XPage;
}

interface ExportState {
  entry: ExportEntry | null;
  set: (entry: ExportEntry | null) => void;
}

export const useExportStore = create<ExportState>((set) => ({
  entry: null,
  set: (entry) => set({ entry }),
}));

/** Registers the export of the page shown (`null` while loading or empty). */
export function useRegisterExport(entry: ExportEntry | null) {
  const set = useExportStore((s) => s.set);
  useEffect(() => {
    set(entry);
  }, [set, entry]);
  useEffect(() => () => set(null), [set]);
}
