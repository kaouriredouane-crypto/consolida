import type { Dim } from '@/backend/generated/Dim';
import type { ViewSpec } from '@/backend/generated/ViewSpec';

export const DEFAULT_SPEC: ViewSpec = {
  rows: [{ kind: 'ENTITY' }],
  columns: 'MEASURES',
  measures: ['REFERENCE', 'COMPARE', 'VARIANCE', 'VARIANCE_PCT'],
  families: [],
  visual: 'TABLE',
};

/** `ENTITY`, `AXIS:CAMPUS`… (value of a select). */
export function dimKey(d: Dim): string {
  return d.kind === 'AXIS' ? `AXIS:${d.code}` : d.kind;
}

export function dimOf(key: string): Dim | null {
  if (key.startsWith('AXIS:')) return { kind: 'AXIS', code: key.slice(5) };
  switch (key) {
    case 'FAMILY':
    case 'ACCOUNT':
    case 'ENTITY':
    case 'BU':
      return { kind: key };
    default:
      return null;
  }
}

/** Keeps a view valid after a change (the core checks it again). */
export function normalize(spec: ViewSpec): ViewSpec {
  const measures = spec.measures.length > 0 ? spec.measures : DEFAULT_SPEC.measures;
  let visual = spec.visual;
  if (visual === 'WATERFALL' && (spec.rows.length !== 1 || spec.columns !== 'MEASURES')) visual = 'TABLE';
  return { ...spec, measures, visual };
}
