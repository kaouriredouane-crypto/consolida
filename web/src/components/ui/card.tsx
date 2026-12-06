import type { HTMLAttributes, ReactNode } from 'react';
import { cn } from '@/lib/cn';

export function Card({ className, ...props }: HTMLAttributes<HTMLElement>) {
  return <section className={cn('border-t border-rule-strong', className)} {...props} />;
}

interface CardHeaderProps {
  title: ReactNode;
  subtitle?: ReactNode;
  action?: ReactNode;
  titleId?: string;
}

export function CardHeader({ title, subtitle, action, titleId }: CardHeaderProps) {
  return (
    <header className="flex items-start justify-between gap-4 pt-4">
      <div className="min-w-0">
        <h2 id={titleId} className="text-h3 font-semibold tracking-tight text-text">
          {title}
        </h2>
        {subtitle ? <p className="mt-1 text-small text-text-2">{subtitle}</p> : null}
      </div>
      {action}
    </header>
  );
}

export function CardBody({ className, ...props }: HTMLAttributes<HTMLDivElement>) {
  return <div className={cn('pt-4 pb-6', className)} {...props} />;
}

export function CardFooter({ className, ...props }: HTMLAttributes<HTMLDivElement>) {
  return <div className={cn('border-t border-border py-3 text-caption text-text-3', className)} {...props} />;
}
