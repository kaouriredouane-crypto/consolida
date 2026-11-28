/** Consolida mark: four blocks consolidating into one (inline SVG, no external asset). */
export function BrandMark({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 32 32" aria-hidden="true" className={className}>
      <rect width="32" height="32" rx="8" className="fill-accent" />
      <path d="M9 9h6v6H9zM17 9h6v6h-6zM9 17h6v6H9z" className="fill-accent-contrast" />
      <path d="M17 17h6v6h-6z" className="fill-accent-contrast" opacity=".45" />
    </svg>
  );
}
