import { clsx, type ClassValue } from 'clsx';
import { extendTailwindMerge } from 'tailwind-merge';

/**
 * The type scale (index.css `--text-*`) declared to tailwind-merge: without
 * it `text-small` was taken for a colour and removed the button's
 * `text-accent-contrast` (axe audit v0.9.3).
 */
const twMerge = extendTailwindMerge({
  extend: { theme: { text: ['display', 'h1', 'h2', 'h3', 'body', 'small', 'caption', 'kpi'] } },
});

/** Merges Tailwind classes, the last one winning. */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
