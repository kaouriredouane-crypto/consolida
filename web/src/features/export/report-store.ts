import { create } from 'zustand';
import type { Comment } from '@/backend/generated/Comment';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XSheet } from './document';
import type { NotesScope } from './pages/notes';
import type { ReportCover } from './write-pdf';

/** What a PDF report needs beyond the page: its cover and its comments. */
export interface ReportInfo {
  cover: ReportCover;
  scope: NotesScope;
  notes: (comments: Comment[], ctx: ExportContext) => XSheet;
}

interface ReportState {
  info: ReportInfo | null;
  set: (info: ReportInfo | null) => void;
}

export const useReportStore = create<ReportState>((set) => ({
  info: null,
  set: (info) => set({ info }),
}));
