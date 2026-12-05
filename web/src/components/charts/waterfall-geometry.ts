/** Step of a cascade, as the core returns it (amounts in cents). */
export interface CascadeStep {
  kind: 'START' | 'DELTA' | 'END';
  amount: number;
}

export type BarTone = 'total' | 'up' | 'down';

export interface CascadeBar {
  /** Invisible part under the bar (stacked bars). */
  base: number;
  /** Visible height (always positive). */
  value: number;
  /** Amount of the step, signed. */
  signed: number;
  tone: BarTone;
}

/**
 * Drawing geometry of a cascade (DESIGN §6.6): start and end bars from 0,
 * each effect floating from the running level. Presentation only — the
 * amounts come from the core; this places them on the chart.
 */
export function cascadeGeometry(steps: CascadeStep[]): CascadeBar[] {
  let running = 0;
  return steps.map((step) => {
    if (step.kind !== 'DELTA') {
      running = step.amount;
      return { base: 0, value: step.amount, signed: step.amount, tone: 'total' };
    }
    const next = running + step.amount;
    const bar: CascadeBar = {
      base: Math.min(running, next),
      value: Math.abs(step.amount),
      signed: step.amount,
      tone: step.amount >= 0 ? 'up' : 'down',
    };
    running = next;
    return bar;
  });
}

/**
 * Vertical range of a cascade. With `truncate`, the axis starts near the
 * effects instead of 0 so that they stay readable next to the totals
 * (stated in the chart subtitle).
 */
export function cascadeRange(
  steps: CascadeStep[],
  bars: CascadeBar[],
  truncate: boolean,
): { min: number | undefined; max: number; low: number; high: number } {
  const top = (b: CascadeBar) => b.base + b.value;
  const levels = bars.flatMap((b) => [b.base, top(b)]);
  const deltaLevels = steps.flatMap((s, i) => {
    const b = bars[i];
    if (!b) return [];
    return s.kind === 'DELTA' ? [b.base, top(b)] : [top(b)];
  });
  const low = Math.min(...deltaLevels);
  const high = Math.max(...levels);
  const min = truncate && low > 0 ? Math.max(0, low - (high - low) * 0.8) : undefined;
  return { min, max: high + (high - low) * 0.12, low, high };
}
