import { describe, expect, it } from 'vitest';
import { cn } from './cn';

describe('cn', () => {
  it('keeps a text colour next to a size of the type scale', () => {
    expect(cn('bg-accent text-accent-contrast', 'text-small')).toBe(
      'bg-accent text-accent-contrast text-small',
    );
    expect(cn('text-body', 'text-small')).toBe('text-small');
    expect(cn('text-text', 'text-text-3')).toBe('text-text-3');
  });
});
