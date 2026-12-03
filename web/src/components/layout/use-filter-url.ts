import { useRouter, useRouterState } from '@tanstack/react-router';
import { useEffect } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { toSearch, useFilters } from '@/stores/filters';

const KEYS = ['p', 'per', 'm', 'from', 'ref', 'cmp', 'n1', 'mode', 'alloc', 'unit'];

/**
 * Mirrors the common filters in the address (EX-D00), on every change and
 * after every navigation, so that a copied link reopens the same view.
 * The address is read once at start-up (see `router.tsx`).
 */
export function useFilterUrl() {
  const router = useRouter();
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const wanted = useFilters(useShallow((s) => toSearch(s)));
  useEffect(() => {
    const current = router.state.location.search as Record<string, unknown>;
    const kept = Object.fromEntries(Object.entries(current).filter(([k]) => !KEYS.includes(k)));
    const next = { ...kept, ...wanted };
    const same =
      Object.keys(next).length === Object.keys(current).length &&
      Object.entries(next).every(([k, v]) => String(current[k]) === v);
    if (same) return;
    void router.navigate({ to: pathname, search: next as never, replace: true });
  }, [router, pathname, wanted]);
}
