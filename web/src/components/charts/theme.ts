import { useSyncExternalStore } from 'react';

/** Chart colours read from the design tokens (DESIGN §2.3), per theme. */
export interface ChartTheme {
  text: string;
  text2: string;
  text3: string;
  border: string;
  grid: string;
  surface: string;
  accent: string;
  positive: string;
  negative: string;
  warning: string;
  graphite: string;
  /** Font of chart labels: the figures font of the current style. */
  font: string;
  series: string[];
  reducedMotion: boolean;
  key: string;
}

let version = 0;
const listeners = new Set<() => void>();

function notify() {
  version += 1;
  listeners.forEach((l) => l());
}

if (typeof document !== 'undefined') {
  new MutationObserver(notify).observe(document.documentElement, {
    attributes: true,
    attributeFilter: ['data-theme', 'data-density', 'data-style', 'style'],
  });
  new MutationObserver(notify).observe(document.head, {
    childList: true,
    subtree: true,
    characterData: true,
  });
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

let cached: { version: number; theme: ChartTheme } | undefined;

function read(): ChartTheme {
  if (cached?.version === version) return cached.theme;
  const style = getComputedStyle(document.documentElement);
  const v = (name: string) => style.getPropertyValue(name).trim();
  const theme: ChartTheme = {
    text: v('--text'),
    text2: v('--text-2'),
    text3: v('--text-3'),
    border: v('--border'),
    grid: v('--grid-line'),
    surface: v('--surface'),
    accent: v('--accent'),
    positive: v('--positive'),
    negative: v('--negative'),
    warning: v('--warning'),
    graphite: v('--graphite'),
    font: v('--font-figures') || FONT,
    series: [1, 2, 3, 4, 5, 6, 7, 8].map((i) => v(`--chart-${i}`)),
    reducedMotion: globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false,
    key: `${document.documentElement.dataset.style ?? 'editorial'}-${document.documentElement.dataset.theme ?? 'light'}-${version}`,
  };
  cached = { version, theme };
  return theme;
}

export function useChartTheme(): ChartTheme {
  return useSyncExternalStore(subscribe, read, read);
}

export const FONT = "'Inter Variable', ui-sans-serif, system-ui, sans-serif";
