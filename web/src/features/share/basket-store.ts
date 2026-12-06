import { create } from 'zustand';
import type { ExportPage } from '@/backend/generated/ExportPage';
import type { ExportEntry } from '@/features/export/export-store';

/**
 * Pages added to the next share (decision of 06/12/2026: pages and saved
 * views, each with the filters it was read with). Kept for the session
 * only; each entry rebuilds its page when the share is created.
 */
export interface BasketItem {
  /** Page and filters: the same view is not added twice. */
  key: string;
  page: ExportPage;
  /** Page title and its scope line, as shown when it was added. */
  label: string;
  detail: string;
  build: ExportEntry['build'];
}

/** Views kept in one share (the core accepts 20 pages). */
export const MAX_BASKET = 20;

interface BasketState {
  items: BasketItem[];
  add: (item: BasketItem) => 'added' | 'present' | 'full';
  remove: (key: string) => void;
  clear: () => void;
}

export const useShareBasket = create<BasketState>((set, get) => ({
  items: [],
  add: (item) => {
    const items = get().items;
    if (items.some((i) => i.key === item.key)) return 'present';
    if (items.length >= MAX_BASKET) return 'full';
    set({ items: [...items, item] });
    return 'added';
  },
  remove: (key) => set({ items: get().items.filter((i) => i.key !== key) }),
  clear: () => set({ items: [] }),
}));
