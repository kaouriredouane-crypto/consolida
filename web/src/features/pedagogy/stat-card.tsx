/** Figure card of the pedagogy screen; `exact` is shown as a tooltip text. */
export function Stat({ label, value, exact }: { label: string; value: string; exact?: string }) {
  return (
    <div
      className="flex h-full flex-col justify-between gap-1 rounded-md border border-border bg-surface px-4 py-3 shadow-card"
      title={exact}
    >
      {/* Wraps on two lines rather than truncating (« Heures d'enseignement »). */}
      <p className="caption-label text-balance text-text-3">{label}</p>
      <p className="text-h1 font-semibold tracking-tight whitespace-nowrap tabular">{value}</p>
    </div>
  );
}
