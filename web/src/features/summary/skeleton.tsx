import { Skeleton } from '@/components/ui/skeleton';

/** Mirrors the final layout of the summary page. */
export function SummarySkeleton() {
  return (
    <div className="mx-auto max-w-[1280px]">
      <Skeleton className="h-4 w-32" />
      <Skeleton className="mt-3 h-9 w-96 max-w-full" />
      <Skeleton className="mt-3 h-4 w-[36rem] max-w-full" />
      <Skeleton className="mt-8 h-16 w-full" />
      <div className="mt-6 grid grid-cols-1 gap-6 sm:grid-cols-2 xl:grid-cols-3">
        {Array.from({ length: 6 }, (_, i) => (
          <Skeleton key={i} className="h-48 rounded-md" />
        ))}
      </div>
      <div className="mt-6 grid grid-cols-1 gap-6 lg:grid-cols-12">
        <Skeleton className="h-80 rounded-md lg:col-span-5" />
        <Skeleton className="h-80 rounded-md lg:col-span-7" />
      </div>
    </div>
  );
}
