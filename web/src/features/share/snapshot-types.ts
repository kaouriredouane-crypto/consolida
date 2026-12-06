/**
 * Snapshot of a read-only share (PRD §12): the pages the user reads, with
 * their figures already formatted as on the screen. The viewer only lays
 * them out; it formats and computes nothing (CLAUDE.md C6). Chart values
 * are plain numbers in the unit of the chart (display scaling only).
 */
export interface ShareSnapshot {
  v: 1;
  lang: 'fr' | 'en';
  title: string;
  holding: string;
  accent: string | null;
  author: string;
  generatedAt: string;
  expiresMs: number;
  pages: SharePage[];
}

export interface SharePage {
  title: string;
  sheets: ShareSheet[];
}

export interface ShareCell {
  /** Text shown in the table. */
  t: string;
  /** Exact value, shown on touch (DESIGN §8); for amounts only. */
  x?: string;
  /** Number or amount: aligned right. */
  n?: true;
}

export interface ShareRow {
  cells: ShareCell[];
  bold?: true;
}

export interface ShareCascadeBar {
  label: string;
  base: number;
  value: number;
  tone: 'total' | 'up' | 'down';
  text: string;
}

export type ShareChart =
  | { kind: 'cascade'; unit: string; bars: ShareCascadeBar[] }
  | {
      kind: 'bar' | 'line';
      unit: string;
      categories: string[];
      series: { name: string; values: (number | null)[]; texts: string[] }[];
    };

export interface ShareSheet {
  title: string;
  subtitle: string;
  source: string;
  /** « Montants en k MAD »; empty when the table has no amount. */
  unitNote: string;
  header: string[];
  labelCols: number;
  rows: ShareRow[];
  chart?: ShareChart;
}
