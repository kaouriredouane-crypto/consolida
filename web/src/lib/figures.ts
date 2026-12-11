/**
 * Numbers the visuals of a page in reading order (« Fig. 1 », « Fig. 2 »…,
 * DESIGN §6.11). Call it once per render, then once per visual actually
 * shown, top to bottom: a hidden visual takes no number.
 */
export function figureCounter(t: (key: 'common.figure', options: { n: number }) => string): () => string {
  let n = 0;
  return () => {
    n += 1;
    return t('common.figure', { n });
  };
}
