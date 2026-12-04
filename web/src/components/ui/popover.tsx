import * as RadixPopover from '@radix-ui/react-popover';
import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

interface PopoverProps {
  /** The trigger (a button). */
  trigger: ReactNode;
  children: ReactNode;
  label: string;
  className?: string;
  /** Controlled state (e.g. to close the panel after an action). */
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}

/** Floating panel under a filter chip (DESIGN §2.5: radius 14, floating shadow). */
export function Popover({ trigger, children, label, className, open, onOpenChange }: PopoverProps) {
  const state = open === undefined ? {} : { open, onOpenChange };
  return (
    <RadixPopover.Root {...state}>
      <RadixPopover.Trigger asChild>{trigger}</RadixPopover.Trigger>
      <RadixPopover.Portal>
        <RadixPopover.Content
          align="start"
          sideOffset={8}
          collisionPadding={16}
          aria-label={label}
          className={cn(
            'z-50 w-80 max-w-[calc(100vw-2rem)] rounded-lg border border-border bg-surface p-4 shadow-float outline-none data-[state=open]:animate-[pop-in_150ms_var(--ease-standard)]',
            className,
          )}
        >
          {children}
        </RadixPopover.Content>
      </RadixPopover.Portal>
    </RadixPopover.Root>
  );
}
