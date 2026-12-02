import { useQuery } from '@tanstack/react-query';
import { Eye, EyeOff } from 'lucide-react';
import { useEffect, useId, useState } from 'react';
import type { PasswordStrength } from '@/backend/generated/PasswordStrength';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

interface PasswordFieldProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
  autoComplete: 'current-password' | 'new-password';
  /** Shows the strength gauge computed by the core (EX-F03). */
  gauge?: boolean;
  error?: string | undefined;
  testId?: string;
}

function useDebounced(value: string, ms: number) {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setDebounced(value), ms);
    return () => clearTimeout(timer);
  }, [value, ms]);
  return debounced;
}

const BAR = ['bg-negative', 'bg-negative', 'bg-warning', 'bg-positive', 'bg-positive'];

export function PasswordField({
  label,
  value,
  onChange,
  autoComplete,
  gauge = false,
  error,
  testId,
}: PasswordFieldProps) {
  const { t, tc } = useCodeT();
  const id = useId();
  const [visible, setVisible] = useState(false);
  const debounced = useDebounced(value, 200);
  const strength = useQuery({
    queryKey: ['password-strength', debounced],
    queryFn: () => rpc<PasswordStrength>({ cmd: 'passwordStrength', args: { password: debounced } }),
    enabled: gauge && debounced.length > 0,
    staleTime: Infinity,
  }).data;
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={id} className="text-small font-medium">
        {label}
      </label>
      <div className="relative">
        <input
          id={id}
          data-testid={testId}
          type={visible ? 'text' : 'password'}
          value={value}
          autoComplete={autoComplete}
          onChange={(e) => onChange(e.target.value)}
          aria-invalid={Boolean(error) || undefined}
          aria-describedby={error ? `${id}-error` : gauge ? `${id}-gauge` : undefined}
          className={cn(
            'h-10 w-full rounded-sm border bg-surface px-3 pe-10 text-body outline-none focus-visible:border-accent',
            error ? 'border-negative' : 'border-border',
          )}
        />
        <button
          type="button"
          onClick={() => setVisible((v) => !v)}
          aria-label={visible ? t('password.hide') : t('password.show')}
          className="absolute end-1 top-1 grid size-8 place-items-center rounded-sm text-text-3 hover:text-text"
        >
          {visible ? (
            <EyeOff className="size-4" aria-hidden="true" />
          ) : (
            <Eye className="size-4" aria-hidden="true" />
          )}
        </button>
      </div>
      {gauge && value ? (
        <div id={`${id}-gauge`} aria-live="polite">
          <div className="flex gap-1" aria-hidden="true">
            {[0, 1, 2, 3, 4].map((i) => (
              <span
                key={i}
                className={cn(
                  'h-1.5 flex-1 rounded-full',
                  strength && i <= strength.score ? BAR[strength.score] : 'bg-surface-2',
                )}
              />
            ))}
          </div>
          <p className="mt-1 text-caption text-text-2" data-testid="password-strength">
            {t('password.strength')} : {strength ? tc(`password.levels.${strength.score}`) : '…'}
            {strength?.hints.length ? ` · ${strength.hints.map((h) => tc(h)).join(' · ')}` : ''}
          </p>
        </div>
      ) : null}
      {error ? (
        <p id={`${id}-error`} className="text-caption text-negative">
          {error}
        </p>
      ) : null}
    </div>
  );
}

/** 20 random characters from the browser CSPRNG (temporary passwords). */
export function generatePassword(): string {
  const alphabet = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789-!';
  const bytes = crypto.getRandomValues(new Uint8Array(20));
  return Array.from(bytes, (b) => alphabet[b % alphabet.length]).join('');
}
