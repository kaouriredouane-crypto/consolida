import type { IfrsBridgeStep as BridgeStep } from '@/backend/generated/IfrsBridgeStep';

/** Name of a step of the bridge: `IFRS 16`, `IAS 19`…, or `IFRS 3`. */
export const stepStandard = (s: BridgeStep) =>
  s.startsWith('IFRS3') ? 'IFRS 3' : s.replace(/^(IFRS|IAS)/, '$1 ');

/**
 * Paragraphs cited by a step, the standard named once per run:
 * `IFRS 16 §22, §26` or `IFRS 3 §B63, IAS 36 §10, IFRS 1 C4(g)`.
 */
export function stepCitation(paragraphs: string[]): string {
  let previous = '';
  return paragraphs
    .map((p) => {
      const cut = p.lastIndexOf(' ');
      const standard = cut > 0 ? p.slice(0, cut) : '';
      const mark = cut > 0 ? p.slice(cut + 1) : p;
      const out = standard === previous ? mark : p;
      previous = standard;
      return out;
    })
    .join(', ');
}
