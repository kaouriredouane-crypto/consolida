import { useId, type InputHTMLAttributes, type ReactNode, type SelectHTMLAttributes } from 'react';
import { cn } from '@/lib/cn';

interface FieldProps {
  label: string;
  help?: string | undefined;
  error?: string | undefined;
  children: (props: { id: string; describedBy: string | undefined; invalid: boolean }) => ReactNode;
}

/** Label above, help below, error inline (DESIGN §5). */
export function Field({ label, help, error, children }: FieldProps) {
  const id = useId();
  const describedBy = error ? `${id}-error` : help ? `${id}-help` : undefined;
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={id} className="text-small font-medium text-text">
        {label}
      </label>
      {children({ id, describedBy, invalid: Boolean(error) })}
      {error ? (
        <p id={`${id}-error`} className="text-caption text-negative">
          {error}
        </p>
      ) : help ? (
        <p id={`${id}-help`} className="text-caption text-text-2">
          {help}
        </p>
      ) : null}
    </div>
  );
}

const control =
  'h-9 w-full rounded-sm border bg-surface px-3 text-body text-text placeholder:text-text-3 ' +
  'transition-colors duration-150 hover:border-text-3 focus-visible:border-accent';

export function Input({
  className,
  invalid,
  ...props
}: InputHTMLAttributes<HTMLInputElement> & { invalid?: boolean }) {
  return (
    <input
      aria-invalid={invalid || undefined}
      className={cn(control, invalid ? 'border-negative' : 'border-border', className)}
      {...props}
    />
  );
}

export function Select({ className, children, ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
  return (
    <select className={cn(control, 'border-border pe-8', className)} {...props}>
      {children}
    </select>
  );
}
