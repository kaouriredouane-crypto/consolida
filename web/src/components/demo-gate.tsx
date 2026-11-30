import type { ReactNode } from 'react';
import type { DemoSnapshot } from '@/backend';
import { ErrorState } from '@/components/ui/error-state';
import { makeLookup, useDemo, type Lookup } from '@/demo/use-demo';

interface DemoGateProps {
  skeleton: ReactNode;
  children: (data: DemoSnapshot, lookup: Lookup) => ReactNode;
}

/** Loading skeleton, readable error or the page (DESIGN §9). */
export function DemoGate({ skeleton, children }: DemoGateProps) {
  const demo = useDemo();
  if (demo.isError) return <ErrorState onRetry={() => void demo.refetch()} />;
  if (!demo.data) {
    return (
      <div aria-busy="true" data-testid="page-skeleton">
        {skeleton}
      </div>
    );
  }
  return <>{children(demo.data, makeLookup(demo.data))}</>;
}
