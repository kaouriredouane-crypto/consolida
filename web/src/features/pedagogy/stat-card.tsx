/** Figure card of the pedagogy screen; `exact` is shown as a tooltip text. */
export function Stat({ label, value, exact }: { label: string; value: string; exact?: string }) {
  return (
    <div className="rounded-md border border-border bg-surface px-4 py-3 shadow-card" title={exact}>
      <p className="caption-label truncate text-text-3">{label}</p>
      <p className="mt-1 text-h1 font-semibold tracking-tight tabular">{value}</p>
    </div>
  );
}
