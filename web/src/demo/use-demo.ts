import { useQuery } from '@tanstack/react-query';
import { getBackend } from '@/backend';
import type { DemoSnapshot } from '@/backend';

/** Demo snapshot computed by the core (WASM in the browser, Rust natively). */
export function useDemo() {
  return useQuery({
    queryKey: ['demo-snapshot'],
    queryFn: async () => (await getBackend()).demoSnapshot(),
  });
}

export interface Lookup {
  entityName: (code: string) => string;
  entityShort: (code: string) => string;
  buName: (code: string) => string;
  buEntity: (code: string) => string;
}

export function makeLookup(snapshot: DemoSnapshot): Lookup {
  const entities = new Map(snapshot.structure.entities.map((e) => [e.code, e]));
  const bus = new Map(
    snapshot.structure.entities.flatMap((e) => e.bus.map((b) => [b.code, { ...b, entity: e.code }])),
  );
  return {
    entityName: (code) => entities.get(code)?.name ?? code,
    entityShort: (code) => entities.get(code)?.shortName ?? code,
    buName: (code) => bus.get(code)?.name ?? code,
    buEntity: (code) => bus.get(code)?.entity ?? '',
  };
}
